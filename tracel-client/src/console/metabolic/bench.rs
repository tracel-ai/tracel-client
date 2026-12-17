use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_with::{DeserializeFromStr, SerializeDisplay};

use crate::console::model::response::CreatedByUserResponse;

/// A bench of a node: Metabolic's performance analysis of the programs the node serves.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicNodeBenchResponse {
    pub id: String,
    pub node_id: String,
    /// `None` when the cluster no longer holds the node.
    pub node_name: Option<String>,
    /// `None` when the user who ordered the bench no longer exists.
    pub requested_by: Option<CreatedByUserResponse>,
    pub requested_at: String,
    pub phase: BenchPhase,
    /// Why the node refused the bench, once its phase is `Refused`.
    pub refusal: Option<BenchRefusalResponse>,
    /// When the report arrived, as RFC 3339.
    pub reported_at: Option<String>,
    /// The format of the report that arrived.
    pub report_format: Option<u32>,
}

/// Where a bench stands. `Ordered`, `Draining`, `Pending`, `Running`, `Done` and `Interrupted`
/// follow it from the order to the node's last word about it; `Reported`, `Refused` and `Lost`
/// end it.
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
pub enum BenchPhase {
    /// The node has not taken the order yet.
    Ordered,
    /// The node lets the replies in progress end before it measures.
    Draining,
    Pending,
    Running,
    /// The node measured everything, and its report has not arrived.
    Done,
    /// The node stopped measuring, and its report has not arrived.
    Interrupted,
    /// The node refused the bench.
    Refused,
    /// The report arrived.
    Reported,
    /// The node stopped naming the bench, or a newer bench replaced it, and no report arrived.
    Lost,
    /// A phase this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchRefusalResponse {
    pub code: String,
    pub message: String,
}

/// A bench as the cluster's list shows it, without its report.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicListedNodeBenchResponse {
    #[serde(flatten)]
    pub bench: MetabolicNodeBenchResponse,
    /// What the node held when the bench was ordered, or `None` when it was not recorded.
    pub configuration: Option<BenchConfigurationSummaryResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchConfigurationSummaryResponse {
    /// The release of the node program, such as `v0.3.17`.
    pub release: Option<String>,
    pub instances: Vec<BenchInstanceSummaryResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchInstanceSummaryResponse {
    /// The program's name.
    pub name: String,
}

/// A bench with what the node held when it was ordered, and its report once it arrived.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicNodeBenchWithReportResponse {
    #[serde(flatten)]
    pub bench: MetabolicNodeBenchResponse,
    pub configuration: Option<BenchConfigurationResponse>,
    /// Metabolic's JSON as the node sent it, which `bench.report_format` says how to read.
    /// The client gives it no type.
    pub report: Option<Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchConfigurationResponse {
    /// The release of the node program, such as `v0.3.17`.
    pub release: Option<String>,
    pub cards: Vec<BenchCardResponse>,
    pub instances: Vec<BenchInstanceResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchCardResponse {
    pub name: Option<String>,
    pub memory_capacity_bytes: Option<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchInstanceResponse {
    /// The program's name.
    pub name: String,
    /// `None` when the registry no longer knows the version.
    pub model_version: Option<BenchModelVersionResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchModelVersionResponse {
    pub model_name: String,
    pub version: u32,
}
