use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};

use crate::console::job::response::JobResponse;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ComputeProvidersResponse {
    pub compute_providers: Vec<ComputeProviderResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ComputeProviderResponse {
    pub compute_provider_name: String,
    pub status: ComputeProviderStatus,
    pub active_job: Option<JobResponse>,
    pub created_at: String,
    /// The target triple of the machine, once its agent has polled.
    pub platform: Option<String>,
    pub token_display_prefix: Option<String>,
}

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    strum::Display,
    strum::EnumString,
    SerializeDisplay,
    DeserializeFromStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum ComputeProviderStatus {
    Idle,
    Busy,
    Inactive,
    /// A status this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ComputeProviderGroupsResponse {
    pub groups: Vec<ComputeProviderGroupResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ComputeProviderGroupResponse {
    pub group_name: String,
    pub compute_providers: Vec<GroupComputeProviderResponse>,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GroupComputeProviderResponse {
    pub compute_provider_name: String,
    pub status: ComputeProviderStatus,
    pub platform: Option<String>,
}
