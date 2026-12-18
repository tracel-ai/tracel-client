use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use serde_with::{DeserializeFromStr, SerializeDisplay};

#[derive(Deserialize, Clone, Debug)]
pub struct MetabolicClusterResponse {
    pub name: String,
    pub url: String,
    /// The group the cluster's log is kept in. The Tracel Console makes it when the first node
    /// writes to it, so a cluster that no node has written to has none.
    pub inference_group: Option<String>,
}

/// A machine of a Metabolic cluster.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicNodeResponse {
    pub id: String,
    pub name: String,
    pub status: NodeStatus,
    pub last_seen_at: Option<String>,
    /// `None` until the node first reports them.
    pub facts: Option<NodeFactsResponse>,
    /// The cards that model instances are placed on, each group with its instances.
    pub groups: Vec<ComputeGroupResponse>,
    pub upgrade: NodeUpgradeResponse,
    /// How lending the node's cards to another node goes, when it is asked to lend them.
    pub lending: Option<NodeLendingResponse>,
    /// The node that runs this one's programs on its cards, when this node only lends them.
    pub controller_node_id: Option<String>,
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
pub enum NodeStatus {
    Enrolled,
    Online,
    Offline,
    Draining,
    Revoked,
    /// A status this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct NodeFactsResponse {
    /// The release of the node program, such as `v0.3.17`.
    pub agent_version: String,
    pub cards: Vec<CardResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CardResponse {
    pub name: Option<String>,
    pub memory_capacity_bytes: Option<u64>,
    /// The labels the card is used by, one per backend that can run on it.
    pub backends: Vec<CardBackendResponse>,
    /// The label the card goes by when it is lent to another node.
    pub lent_as: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CardBackendResponse {
    pub label: String,
    pub default: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ComputeGroupResponse {
    pub devices: Vec<GroupDeviceResponse>,
    pub instances: Vec<ProgramInstanceResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum GroupDeviceResponse {
    /// A card of the node itself, by its label, such as `cuda:0`.
    Own(String),
    /// A card another node lends to this one.
    Lent { node_id: String, label: String },
}

/// A program placed on the cards of a group.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProgramInstanceResponse {
    pub program_id: String,
    /// The program's name.
    pub name: String,
    /// The phase the node last reported, or `None` when it reports none.
    pub phase: Option<InstancePhase>,
    pub fault_code: Option<String>,
    pub fault_message: Option<String>,
    /// Since when the load has made no progress, while it makes none.
    pub stalled_since: Option<String>,
    pub last_load: Option<InstanceLoadResponse>,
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
pub enum InstancePhase {
    Queued,
    Downloading,
    LoadingWeights,
    BuildingKernels,
    Ready,
    Benching,
    Faulted,
    /// A phase this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InstanceLoadResponse {
    pub start: Option<LoadStart>,
    pub took_ms: u64,
}

/// How a load began: `Hot` with its kernels already stored, `Tuned` building them from a known
/// tuning, `Cold` also measuring one.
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
pub enum LoadStart {
    Hot,
    Tuned,
    Cold,
    /// A start this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct NodeUpgradeResponse {
    /// The newest release the node can move to, or `None` when it runs it.
    pub available_version: Option<String>,
    /// The upgrade the node was asked for and has not finished.
    pub requested: Option<RequestedUpgradeResponse>,
    pub last_failure: Option<FailedUpgradeResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RequestedUpgradeResponse {
    pub version: String,
    pub requested_at: String,
    /// What the node reports it is doing, or `None` before it starts.
    pub phase: Option<UpgradePhase>,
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
pub enum UpgradePhase {
    Downloading,
    Restarting,
    /// A phase this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FailedUpgradeResponse {
    pub version: String,
    pub code: String,
    pub message: String,
    pub failed_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct NodeLendingResponse {
    /// The cards asked for, by the label each goes by when lent.
    pub devices: Vec<String>,
    pub phase: LendingPhase,
    /// Why the node refused to lend its cards, when it refused.
    pub refusal_reason: Option<String>,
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
pub enum LendingPhase {
    Waiting,
    Lent,
    Refused,
    /// A phase this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

/// A model version and the settings it is served with, under the model name clients call.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicProgramResponse {
    pub id: String,
    pub name: String,
    /// `None` when the registry no longer knows the version.
    pub model_version: Option<ServedModelVersionResponse>,
    pub model_version_id: String,
    pub settings: Map<String, Value>,
    /// Whether a node holds the program, which then cannot be changed.
    pub in_use: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ServedModelVersionResponse {
    pub namespace: String,
    pub project: String,
    pub model_name: String,
    pub version: u32,
}

#[derive(Deserialize)]
pub struct MetabolicNodeListResponse {
    pub nodes: Vec<MetabolicNodeResponse>,
}

#[derive(Deserialize)]
pub struct MetabolicProgramListResponse {
    pub programs: Vec<MetabolicProgramResponse>,
}
