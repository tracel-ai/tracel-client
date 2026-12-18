#[cfg(feature = "console")]
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Url;
use reqwest::header::{AUTHORIZATION, HeaderValue, USER_AGENT};
#[cfg(feature = "console")]
use reqwest::header::{CONTENT_ENCODING, HeaderMap};
use rustls::ClientConfig;

#[cfg(feature = "console")]
use crate::console::{AccessToken, AppSession};
use crate::error::{ApiErrorBody, ApiErrorCode, ClientError};
use crate::tls::tls_config;
use crate::user_agent::UserAgent;

const API_CALL_TIMEOUT: Duration = Duration::from_secs(120);

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Auth {
    None,
    Bearer(HeaderValue),
    #[cfg(feature = "console")]
    AppSession(AppSession),
}

#[allow(dead_code)]
impl Auth {
    /// An `Authorization: Bearer` credential, marked sensitive so that logging
    /// a request never prints it.
    pub fn bearer(token: &str) -> Result<Self, ClientError> {
        bearer_header(token).map(Auth::Bearer)
    }

    /// An app session renews an access token about to expire first.
    pub fn present(&self) -> Result<Presented, ClientError> {
        match self {
            Auth::None => Ok(Presented::Nothing),
            Auth::Bearer(value) => Ok(Presented::Bearer(value.clone())),
            #[cfg(feature = "console")]
            Auth::AppSession(session) => {
                let access_token = session.access_token()?;
                let header = bearer_header(access_token.as_str())?;
                Ok(Presented::AppSessionAccess(access_token, header))
            }
        }
    }

    /// What to carry instead of `refused`, which the server answered with 401,
    /// or `None` when this credential cannot be renewed.
    pub fn present_after_refusal(
        &self,
        refused: &Presented,
    ) -> Result<Option<Presented>, ClientError> {
        match (self, refused) {
            #[cfg(feature = "console")]
            (Auth::AppSession(session), Presented::AppSessionAccess(rejected, _)) => {
                let access_token = session.access_token_after_rejection(rejected)?;
                let header = bearer_header(access_token.as_str())?;
                Ok(Some(Presented::AppSessionAccess(access_token, header)))
            }
            _ => Ok(None),
        }
    }
}

/// What one request carries, resolved from its [`Auth`] when it leaves.
pub enum Presented {
    Nothing,
    Bearer(HeaderValue),
    #[cfg(feature = "console")]
    AppSessionAccess(AccessToken, HeaderValue),
}

impl Presented {
    pub fn header(&self) -> Option<&HeaderValue> {
        match self {
            Presented::Nothing => None,
            Presented::Bearer(value) => Some(value),
            #[cfg(feature = "console")]
            Presented::AppSessionAccess(_, value) => Some(value),
        }
    }
}

fn bearer_header(token: &str) -> Result<HeaderValue, ClientError> {
    let mut value = HeaderValue::from_str(&format!("Bearer {token}"))
        .map_err(|_| ClientError::Unauthenticated)?;
    value.set_sensitive(true);
    Ok(value)
}

#[derive(Debug, Clone)]
pub struct ApiTransport {
    http_client: reqwest::blocking::Client,
    tls: Arc<ClientConfig>,
    user_agent: UserAgent,
    base_url: Url,
    auth: Auth,
}

#[allow(unused)]
impl ApiTransport {
    pub fn new(base_url: Url) -> Self {
        let tls = tls_config().expect("failed to build the TLS config of the client");
        let http_client = reqwest::blocking::Client::builder()
            .timeout(API_CALL_TIMEOUT)
            .tls_backend_preconfigured(offering_http2(tls.clone()))
            .build()
            .expect("failed to build HTTP client");
        Self {
            http_client,
            tls: Arc::new(tls),
            user_agent: UserAgent::default(),
            base_url: with_trailing_slash(base_url),
            auth: Auth::None,
        }
    }

    pub fn with_user_agent(mut self, user_agent: UserAgent) -> Self {
        self.user_agent = user_agent;
        self
    }

    pub fn with_auth(mut self, auth: Auth) -> Self {
        self.auth = auth;
        self
    }

    pub fn base_url(&self) -> &Url {
        &self.base_url
    }

    pub fn auth(&self) -> &Auth {
        &self.auth
    }

    pub fn user_agent(&self) -> &UserAgent {
        &self.user_agent
    }

    /// The TLS config HTTP requests use, without the HTTP versions they offer.
    pub fn tls(&self) -> &Arc<ClientConfig> {
        &self.tls
    }

    pub fn request(
        &self,
        method: reqwest::Method,
        path: impl AsRef<str>,
    ) -> Result<reqwest::blocking::RequestBuilder, ClientError> {
        let presented = self.auth.present()?;
        Ok(self.request_carrying(method, self.join(path.as_ref()), &presented))
    }

    fn request_carrying(
        &self,
        method: reqwest::Method,
        url: Url,
        presented: &Presented,
    ) -> reqwest::blocking::RequestBuilder {
        let request = self
            .http_client
            .request(method, url)
            .header(USER_AGENT, self.user_agent.header())
            .header("X-SDK-Version", env!("CARGO_PKG_VERSION"));

        match presented.header() {
            Some(value) => request.header(AUTHORIZATION, value.clone()),
            None => request,
        }
    }

    pub fn get_json<R>(&self, path: impl AsRef<str>) -> Result<R, ClientError>
    where
        R: for<'de> serde::Deserialize<'de>,
    {
        let response = self.req(reqwest::Method::GET, path, None::<serde_json::Value>)?;
        let bytes = response.bytes()?;
        Ok(serde_json::from_slice::<R>(&bytes)?)
    }

    /// The body of a GET, un-gzipped when the server gzipped it: the HTTP client does not decode
    /// on its own.
    #[cfg(feature = "console")]
    pub fn get_bytes(&self, path: impl AsRef<str>) -> Result<Vec<u8>, ClientError> {
        let response = self.req(reqwest::Method::GET, path, None::<serde_json::Value>)?;
        let gzipped = is_gzipped(response.headers());
        let body = response.bytes()?;
        match gzipped {
            true => gunzip(&body),
            false => Ok(body.to_vec()),
        }
    }

    pub fn get(&self, path: impl AsRef<str>) -> Result<(), ClientError> {
        self.req(reqwest::Method::GET, path, None::<serde_json::Value>)
            .map(|_| ())
    }

    pub fn get_optional_json<R>(&self, path: impl AsRef<str>) -> Result<Option<R>, ClientError>
    where
        R: for<'de> serde::Deserialize<'de>,
    {
        let response = self.req(reqwest::Method::GET, path, None::<serde_json::Value>)?;
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(None);
        }

        let bytes = response.bytes()?;
        Ok(Some(serde_json::from_slice::<R>(&bytes)?))
    }

    pub fn post_json<T, R>(&self, path: impl AsRef<str>, body: Option<T>) -> Result<R, ClientError>
    where
        T: serde::Serialize,
        R: for<'de> serde::Deserialize<'de>,
    {
        let response = self.req(reqwest::Method::POST, path, body)?;
        let bytes = response.bytes()?;
        Ok(serde_json::from_slice::<R>(&bytes)?)
    }

    pub fn post<T>(&self, path: impl AsRef<str>, body: Option<T>) -> Result<(), ClientError>
    where
        T: serde::Serialize,
    {
        self.req(reqwest::Method::POST, path, body).map(|_| ())
    }

    pub fn patch_json<T, R>(&self, path: impl AsRef<str>, body: Option<T>) -> Result<R, ClientError>
    where
        T: serde::Serialize,
        R: for<'de> serde::Deserialize<'de>,
    {
        let response = self.req(reqwest::Method::PATCH, path, body)?;
        let bytes = response.bytes()?;
        Ok(serde_json::from_slice::<R>(&bytes)?)
    }

    /// Send a JSON body via PUT and deserialize the JSON response.
    pub fn put_json<T, R>(&self, path: impl AsRef<str>, body: Option<T>) -> Result<R, ClientError>
    where
        T: serde::Serialize,
        R: for<'de> serde::Deserialize<'de>,
    {
        let response = self.req(reqwest::Method::PUT, path, body)?;
        let bytes = response.bytes()?;
        Ok(serde_json::from_slice::<R>(&bytes)?)
    }

    pub fn put<T>(&self, path: impl AsRef<str>, body: Option<T>) -> Result<(), ClientError>
    where
        T: serde::Serialize,
    {
        self.req(reqwest::Method::PUT, path, body).map(|_| ())
    }

    pub fn delete(&self, path: impl AsRef<str>) -> Result<(), ClientError> {
        self.req(reqwest::Method::DELETE, path, None::<serde_json::Value>)
            .map(|_| ())
    }

    pub fn delete_json<R>(&self, path: impl AsRef<str>) -> Result<R, ClientError>
    where
        R: for<'de> serde::Deserialize<'de>,
    {
        let response = self.req(reqwest::Method::DELETE, path, None::<serde_json::Value>)?;
        let bytes = response.bytes()?;
        Ok(serde_json::from_slice::<R>(&bytes)?)
    }

    pub fn req<T: serde::Serialize>(
        &self,
        method: reqwest::Method,
        path: impl AsRef<str>,
        body: Option<T>,
    ) -> Result<reqwest::blocking::Response, ClientError> {
        let body = body.map(|body| serde_json::to_vec(&body)).transpose()?;
        let url = self.join(path.as_ref());

        let presented = self.auth.present()?;
        let response = self.send(method.clone(), url.clone(), &presented, body.clone())?;
        if response.status() != reqwest::StatusCode::UNAUTHORIZED {
            return response.map_to_tracel_err();
        }

        match self.auth.present_after_refusal(&presented)? {
            Some(renewed) => self.send(method, url, &renewed, body)?.map_to_tracel_err(),
            None => response.map_to_tracel_err(),
        }
    }

    fn send(
        &self,
        method: reqwest::Method,
        url: Url,
        presented: &Presented,
        body: Option<Vec<u8>>,
    ) -> Result<reqwest::blocking::Response, ClientError> {
        let request = self.request_carrying(method, url, presented);
        let request = match body {
            Some(body) => request
                .body(body)
                .header(reqwest::header::CONTENT_TYPE, "application/json"),
            None => request,
        };

        tracing::debug!("Sending request to Burn API: {:?}", request);
        let response = request.send()?;
        tracing::debug!("Received response from Burn API: {:?}", response);

        Ok(response)
    }

    pub fn join(&self, path: &str) -> Url {
        self.join_versioned(path, 1)
    }

    /// [`join`](Self::join) with the `ws` scheme, or `wss` for a server reached over `https`.
    pub fn join_websocket(&self, path: &str) -> Url {
        let mut url = self.join(path);
        let scheme = if self.base_url.scheme() == "https" {
            "wss"
        } else {
            "ws"
        };
        url.set_scheme(scheme)
            .expect("Should be able to set ws scheme");
        url
    }

    fn join_versioned(&self, path: &str, version: u8) -> Url {
        self.base_url
            .join(&format!("v{version}/"))
            .unwrap()
            .join(path)
            .expect("Should be able to join url")
    }
}

fn with_trailing_slash(mut base_url: Url) -> Url {
    if !base_url.path().ends_with('/') {
        let path = format!("{}/", base_url.path());
        base_url.set_path(&path);
    }
    base_url
}

pub trait ResponseExt {
    fn map_to_tracel_err(self) -> Result<reqwest::blocking::Response, ClientError>;
}

impl ResponseExt for reqwest::blocking::Response {
    fn map_to_tracel_err(self) -> Result<reqwest::blocking::Response, ClientError> {
        if self.status().is_success() {
            Ok(self)
        } else {
            match self.status() {
                reqwest::StatusCode::NOT_FOUND => {
                    let code = self
                        .text()
                        .ok()
                        .and_then(|text| text.parse::<serde_json::Value>().ok())
                        .and_then(|value| serde_json::from_value::<ApiErrorBody>(value).ok())
                        .map(|body| body.code);

                    match code {
                        Some(code) => Err(ClientError::NotFoundWithCode(code)),
                        None => Err(ClientError::NotFound),
                    }
                }
                reqwest::StatusCode::UNAUTHORIZED => Err(ClientError::Unauthenticated),
                reqwest::StatusCode::INTERNAL_SERVER_ERROR => Err(ClientError::InternalServerError),
                status => {
                    let body = self
                        .text()
                        .map_err(|e| ClientError::UnknownError(e.to_string()))?
                        .parse::<serde_json::Value>()
                        .and_then(serde_json::from_value::<ApiErrorBody>)
                        .unwrap_or_else(|e| ApiErrorBody {
                            code: ApiErrorCode::Unknown,
                            message: e.to_string(),
                        });
                    Err(match body.code {
                        ApiErrorCode::CredentialNotAllowed => ClientError::CredentialNotAllowed,
                        ApiErrorCode::ApiKeyOutsideItsNamespace => {
                            ClientError::ApiKeyOutsideItsNamespace(body.message)
                        }
                        _ => ClientError::ApiError { status, body },
                    })
                }
            }
        }
    }
}

#[cfg(feature = "console")]
fn is_gzipped(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_ENCODING)
        .is_some_and(|encoding| encoding.as_bytes().eq_ignore_ascii_case(b"gzip"))
}

#[cfg(feature = "console")]
fn gunzip(body: &[u8]) -> Result<Vec<u8>, ClientError> {
    let mut unzipped = Vec::new();
    flate2::read::GzDecoder::new(body)
        .read_to_end(&mut unzipped)
        .map_err(|error| ClientError::UnknownError(format!("Can't unzip the response: {error}")))?;
    Ok(unzipped)
}

/// Offers HTTP/2 then HTTP/1.1, as the TLS config reqwest builds by default does.
fn offering_http2(mut tls: ClientConfig) -> ClientConfig {
    tls.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    tls
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "console")]
    #[test]
    fn given_no_content_encoding_when_reading_a_body_then_it_is_not_gzipped() {
        assert!(!is_gzipped(&HeaderMap::new()));
    }

    #[cfg(feature = "console")]
    #[test]
    fn given_an_upper_case_gzip_encoding_when_reading_a_body_then_it_is_gzipped() {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_ENCODING, HeaderValue::from_static("GZIP"));

        assert!(is_gzipped(&headers));
    }

    #[cfg(feature = "console")]
    #[test]
    fn given_a_corrupt_gzip_body_when_unzipping_it_then_it_is_an_error() {
        let result = gunzip(b"not gzip at all");

        assert!(matches!(result, Err(ClientError::UnknownError(_))));
    }

    #[test]
    fn tls_config_runs_on_ring_and_offers_http2() {
        let config = offering_http2(tls_config().unwrap());

        assert_eq!(
            config.crypto_provider().cipher_suites,
            rustls::crypto::ring::default_provider().cipher_suites
        );
        assert_eq!(
            config.alpn_protocols,
            [b"h2".to_vec(), b"http/1.1".to_vec()]
        );
    }
}
