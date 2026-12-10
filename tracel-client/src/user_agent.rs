use reqwest::header::HeaderValue;
use thiserror::Error;

/// The `User-Agent` a client sends with every request, by default this crate's name and
/// version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserAgent(HeaderValue);

impl UserAgent {
    /// Names the calling program, such as `my-program/1.2.0 (linux x86_64)`.
    ///
    /// Fails when `value` is blank or cannot be sent as a header.
    pub fn new(value: &str) -> Result<Self, InvalidUserAgent> {
        if value.trim().is_empty() {
            return Err(InvalidUserAgent);
        }
        HeaderValue::from_str(value)
            .map(Self)
            .map_err(|_| InvalidUserAgent)
    }

    pub fn header(&self) -> &HeaderValue {
        &self.0
    }
}

impl Default for UserAgent {
    fn default() -> Self {
        Self(HeaderValue::from_static(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        )))
    }
}

/// The value given to [`UserAgent::new`] cannot be sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("A User-Agent must be a single line of visible ASCII characters and not be blank")]
pub struct InvalidUserAgent;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_name_version_and_platform_when_creating_a_user_agent_then_it_is_kept() {
        let user_agent = UserAgent::new("my-program/1.2.0 (linux x86_64)").unwrap();

        assert_eq!(user_agent.header(), "my-program/1.2.0 (linux x86_64)");
    }

    #[test]
    fn given_a_line_break_when_creating_a_user_agent_then_it_is_rejected() {
        let user_agent = UserAgent::new("my-program/1.2.0\r\nX-Injected: yes");

        assert_eq!(user_agent, Err(InvalidUserAgent));
    }

    #[test]
    fn given_a_blank_value_when_creating_a_user_agent_then_it_is_rejected() {
        let user_agent = UserAgent::new("  ");

        assert_eq!(user_agent, Err(InvalidUserAgent));
    }
}
