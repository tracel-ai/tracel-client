use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};

/// Who can access a project: kept in sync with the server's own `private`/`public` values.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    /// Only the owner and users explicitly granted access can see the project.
    Private,
    /// Every user can see the project.
    Public,
}

/// What a project is for, which is fixed when it is created.
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    strum::Display,
    strum::EnumString,
    SerializeDisplay,
    DeserializeFromStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum ProjectType {
    /// Experiments, models, datasets and jobs. What the Tracel Console makes when no type is
    /// asked for.
    #[default]
    Mlops,
    /// A Metabolic cluster that serves models.
    Metabolic,
    /// A type this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

/// Operating system of a binary target. Serializes to match the server's
/// `OperatingSystem` enum (lowercase: `windows`, `linux`, `macos`).
#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    Windows,
    Linux,
    Macos,
}

/// CPU architecture of a binary target. Serializes to match the server's
/// `Architecture` enum (lowercase: `x86_64`, `arm64`).
#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Arch {
    X86_64,
    Arm64,
}

/// A single compiled binary in a `binaries` code version.
#[derive(Debug, Serialize, Clone)]
pub struct PublishBinaryRequest {
    pub os: Os,
    pub architecture: Arch,
    pub checksum: String,
    pub size: u64,
}

/// The single source archive in a `source` code version.
#[derive(Debug, Serialize, Clone)]
pub struct PublishSourceRequest {
    pub checksum: String,
    pub size: u64,
}

/// The artifact a code version describes: either a set of compiled binaries
/// (each tagged with its OS/arch) or a single source archive. Serialized with an
/// internal `type` tag to match the server's `PublishArtifactRequest`.
#[derive(Debug, Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PublishArtifactRequest {
    Binaries { binaries: Vec<PublishBinaryRequest> },
    Source { source: PublishSourceRequest },
}

/// Body of `POST /projects/{owner}/{project}/code/upload`.
#[derive(Debug, Serialize, Clone)]
pub struct PublishProjectVersionRequest {
    pub digest: String,
    pub artifact: PublishArtifactRequest,
}
