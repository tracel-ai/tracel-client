use std::fmt::{Debug, Formatter};

use serde::{Deserialize, Serialize};

use crate::console::model::response::CreatedByUserResponse;

/// A key that lets clients call a cluster's models, as listed: its secret is shown only
/// when the key is created.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicClusterKeyResponse {
    pub id: String,
    pub name: String,
    /// The start of the secret, enough to tell keys apart.
    pub display_prefix: String,
    /// `None` when the user who created the key no longer exists.
    pub created_by: Option<CreatedByUserResponse>,
    pub created_at: String,
    /// When the key stops opening the cluster, as RFC 3339. `None` for a key that never
    /// expires.
    pub expires_at: Option<String>,
    /// When the key was revoked, as RFC 3339. A revoked key stays listed.
    pub revoked_at: Option<String>,
}

/// A key as it is created, with the secret that only this answer holds.
#[derive(Deserialize, Clone, Debug)]
pub struct MintedMetabolicClusterKeyResponse {
    #[serde(flatten)]
    pub key: MetabolicClusterKeyResponse,
    pub secret: ClusterKeySecret,
}

/// The secret of a cluster key, `tcl_ck_...`. It never serializes, and [`Debug`] redacts it.
#[derive(Deserialize, Clone, PartialEq, Eq)]
#[serde(transparent)]
pub struct ClusterKeySecret(String);

impl ClusterKeySecret {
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
impl Debug for ClusterKeySecret {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("ClusterKeySecret([REDACTED])")
    }
}

#[derive(Serialize)]
pub struct MintKeyRequest<'a> {
    pub name: &'a str,
    pub expires_at: Option<&'a str>,
}

#[derive(Deserialize)]
pub struct KeyListResponse {
    pub keys: Vec<MetabolicClusterKeyResponse>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_created_key_when_printing_it_for_debugging_then_the_secret_is_redacted() {
        let created = MintedMetabolicClusterKeyResponse {
            key: MetabolicClusterKeyResponse {
                id: "id".into(),
                name: "support-bot".into(),
                display_prefix: "tcl_ck_k3x9".into(),
                created_by: None,
                created_at: "2026-12-15T09:00:00.000Z".into(),
                expires_at: None,
                revoked_at: None,
            },
            secret: ClusterKeySecret::new("tcl_ck_k3x9Qm2v7B4n8C1z6W5x0R3t9Y2u7I4o1"),
        };

        let printed = format!("{created:?}");

        assert!(!printed.contains("Qm2v7B4n8"), "{printed}");
    }
}
