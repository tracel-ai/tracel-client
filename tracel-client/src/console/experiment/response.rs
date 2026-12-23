use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use serde_with::{DeserializeFromStr, SerializeDisplay};

use crate::metric::{MetricGoal, NonFiniteAsText};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct ExperimentResponse {
    pub experiment_num: i32,
    pub name: Option<String>,
    pub attributes: HashMap<String, Value>,
}

/// The complete experiment returned by the v1 read endpoints.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExperimentDetailsResponse {
    pub id: i32,
    pub experiment_num: i32,
    pub project_id: i32,
    pub name: Option<String>,
    pub status: ExperimentStatus,
    pub description: String,
    pub config: Value,
    pub created_by: CreatedByUserResponse,
    pub created_at: String,
    pub configurations: HashMap<String, Value>,
    pub attributes: HashMap<String, Value>,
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
pub enum ExperimentStatus {
    New,
    Running,
    Completed,
    Failed,
    CancelRequested,
    /// A status this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreatedByUserResponse {
    pub id: i32,
    pub username: String,
    pub namespace: String,
    pub profile_picture_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricEntryResponse {
    pub epoch: usize,
    pub iteration: usize,
    pub value: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricGroupResponse {
    pub name: String,
    pub entries: Vec<MetricEntryResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricResponse {
    pub groups: Vec<MetricGroupResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricMetadataResponse {
    pub metric_types: Vec<String>,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricSummaryGroupResponse {
    pub group: String,
    pub optimal_value: f64,
    pub epoch: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricSummaryResponse {
    pub groups: Vec<MetricSummaryGroupResponse>,
}

/// What the metrics of an experiment are, and where each of their series stands.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricOverviewResponse {
    pub definitions: Vec<MetricDefinitionResponse>,
    pub series: Vec<SeriesOverviewResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricDefinitionResponse {
    pub name: String,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub goal: Option<MetricGoal>,
    /// Whether other metrics can be charted against this one, such as an epoch.
    pub axis: bool,
}

/// What identifies a series within its experiment.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SeriesKeyResponse {
    pub name: String,
    pub labels: BTreeMap<String, String>,
    pub activity: Option<u64>,
}

#[serde_with::serde_as]
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SeriesOverviewResponse {
    #[serde(flatten)]
    pub key: SeriesKeyResponse,
    /// The value set for the series itself, or else its last one.
    #[serde_as(as = "Option<NonFiniteAsText>")]
    pub value: Option<f64>,
    /// `None` when the metric has no goal.
    pub best: Option<ObservationResponse>,
    /// `None` when the series has no points.
    pub statistics: Option<SeriesStatisticsResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SeriesStatisticsResponse {
    pub points: u64,
    pub non_finite_points: u64,
    pub first: ObservationResponse,
    pub last: ObservationResponse,
    /// The lowest finite value.
    pub lowest: Option<ObservationResponse>,
    /// The highest finite value.
    pub highest: Option<ObservationResponse>,
}

#[serde_with::serde_as]
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ObservationResponse {
    pub step: u64,
    #[serde_as(as = "NonFiniteAsText")]
    pub value: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricBucketsResponse {
    pub series: Vec<SeriesBucketsResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SeriesBucketsResponse {
    #[serde(flatten)]
    pub key: SeriesKeyResponse,
    pub buckets: Vec<MetricBucketResponse>,
}

/// The points of a series between two steps, summed up for a chart.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricBucketResponse {
    pub first_step: u64,
    pub last_step: u64,
    pub last_time_ms: Option<i64>,
    pub points: u64,
    /// `None` when no value of the bucket is finite.
    pub finite: Option<FiniteValuesResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FiniteValuesResponse {
    pub points: u64,
    pub lowest: f64,
    pub highest: f64,
    pub average: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricPointsResponse {
    pub series: Vec<SeriesPointsResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SeriesPointsResponse {
    #[serde(flatten)]
    pub key: SeriesKeyResponse,
    pub points: Vec<MetricPointResponse>,
    /// Whether the range holds more points after these.
    pub has_more: bool,
}

#[serde_with::serde_as]
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricPointResponse {
    pub step: u64,
    pub time_ms: Option<i64>,
    #[serde_as(as = "NonFiniteAsText")]
    pub value: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActivityMeterResponse {
    pub unit: Option<String>,
    pub total: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActivityTreeResponse {
    pub roots: Vec<ActivityResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActivityResponse {
    pub id: u64,
    pub parent: Option<u64>,
    pub name: String,
    pub cancellable: bool,
    pub meter: Option<ActivityMeterResponse>,
    pub current: Option<u64>,
    pub cancel_requested_at: Option<String>,
    pub status: Option<String>,
    pub attributes: Map<String, Value>,
    pub last_message: Option<String>,
    pub started_at: String,
    pub updated_at: String,
    pub finished_at: Option<String>,
    pub children: Vec<ActivityResponse>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevelResponse {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExperimentLogItemResponse {
    /// Sequence number to pass as `after` when tailing logs.
    pub seq: u64,
    pub log_level: LogLevelResponse,
    pub timestamp: String,
    pub message: String,
    pub metadata: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExperimentLogQueryResponse {
    pub running: bool,
    pub items: Vec<ExperimentLogItemResponse>,
    pub has_more: bool,
    /// Offset for the next page in time-range mode.
    pub next_cursor: Option<u32>,
    pub total: u64,
}
