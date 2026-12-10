use reqwest::blocking::{Client, ClientBuilder};
use rustls::ClientConfig;
use thiserror::Error;

use crate::tls::tls_config;

/// The certificates of the system could not be used to verify servers.
#[derive(Debug, Error)]
#[error("failed to set up TLS: {0}")]
pub struct TlsSetupError(rustls::Error);

/// Starts an HTTP client for requests that are not calls to the Tracel API, such as a
/// transfer to a presigned URL, with the TLS setup of this crate's own clients.
///
/// Servers are verified against the system's certificates, or against the bundled Mozilla
/// roots on a system that has none. Everything else is reqwest's default, its 30-second
/// timeout included, and none of the Tracel API's headers are sent.
///
/// # Errors
///
/// Returns an error when the system has certificates and none of them can be loaded.
pub fn http_client_builder() -> Result<ClientBuilder, TlsSetupError> {
    tls_config()
        .map(http_client_builder_with)
        .map_err(TlsSetupError)
}

/// [`http_client_builder`] on a TLS config that its caller also uses for other connections.
pub fn http_client_builder_with(tls: ClientConfig) -> ClientBuilder {
    Client::builder().tls_backend_preconfigured(offering_http2(tls))
}

/// Offers HTTP/2 then HTTP/1.1, as the TLS config reqwest builds by default does.
fn offering_http2(mut tls: ClientConfig) -> ClientConfig {
    tls.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    tls
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn given_the_tls_config_of_this_crate_when_building_an_http_client_then_reqwest_accepts_it() {
        let client = http_client_builder().unwrap().build();

        assert!(client.is_ok());
    }
}
