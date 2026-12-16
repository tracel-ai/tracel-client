use std::fmt::{Debug, Formatter};

use serde::{Deserialize, Serialize};

/// A token that lets one machine join a cluster as a node, as it is issued: its secret is
/// shown only here.
#[derive(Deserialize, Clone, Debug)]
pub struct IssuedMetabolicNodeEnrollmentTokenResponse {
    pub id: String,
    /// The name the node will have once the machine enrolls.
    pub node_name: String,
    /// When the token stops being accepted, as RFC 3339.
    pub expires_at: String,
    pub secret: EnrollmentTokenSecret,
}

/// The secret of an enrollment token, which a machine gives to `metabolic-node enroll`. It
/// never serializes, and [`Debug`] redacts it.
#[derive(Deserialize, Clone, PartialEq, Eq)]
#[serde(transparent)]
pub struct EnrollmentTokenSecret(String);

impl EnrollmentTokenSecret {
    pub fn new(secret: impl Into<String>) -> Self {
        Self(secret.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

/// Redacts the secret.
impl Debug for EnrollmentTokenSecret {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("EnrollmentTokenSecret([REDACTED])")
    }
}

#[derive(Serialize)]
pub struct IssueEnrollmentTokenRequest<'a> {
    pub node_name: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_an_issued_token_when_printing_it_for_debugging_then_the_secret_is_redacted() {
        let issued = IssuedMetabolicNodeEnrollmentTokenResponse {
            id: "id".into(),
            node_name: "gpu-1".into(),
            expires_at: "2026-12-16T14:32:00.000Z".into(),
            secret: EnrollmentTokenSecret::new("k3x9Qm2v7B4n8C1z6W5x0R3t9Y2u7I4o1"),
        };

        let printed = format!("{issued:?}");

        assert!(!printed.contains("Qm2v7B4n8"), "{printed}");
    }
}
