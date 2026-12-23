use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde_json::Value;

use crate::metric::{MetricGoal, NonFiniteAsText};

pub use crate::station::upload::PresignedUploadUrlResponse;

#[derive(Debug, Clone, Deserialize)]
pub struct ExperimentResponse {
    pub id: i32,
    pub experiment_num: i32,
    pub name: Option<String>,
    pub status: String,
    pub description: String,
    pub created_at: String,
    pub arguments: Value,
    pub inputs: Vec<ExperimentInputResponse>,
    pub configurations: HashMap<String, Value>,
    pub attributes: HashMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ExperimentInputResponse {
    Artifact { artifact_id: String },
    Model { model_version_id: String },
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExperimentListResponse {
    pub items: Vec<ExperimentResponse>,
    pub total: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricMetadataResponse {
    pub metric_types: Vec<String>,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricSummaryGroupResponse {
    pub group: String,
    pub optimal_value: f64,
    pub epoch: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricSummaryResponse {
    pub groups: Vec<MetricSummaryGroupResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricEntryResponse {
    pub epoch: usize,
    pub iteration: usize,
    pub value: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricGroupResponse {
    pub name: String,
    pub entries: Vec<MetricEntryResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricResponse {
    pub groups: Vec<MetricGroupResponse>,
}

/// What the metrics of an experiment are, and where each of their series stands.
#[derive(Debug, Clone, Deserialize)]
pub struct MetricOverviewResponse {
    pub definitions: Vec<MetricDefinitionResponse>,
    pub series: Vec<SeriesOverviewResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricDefinitionResponse {
    pub name: String,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub goal: Option<MetricGoal>,
    /// Whether other metrics can be charted against this one, such as an epoch.
    pub axis: bool,
}

/// What identifies a series within its experiment.
#[derive(Debug, Clone, Deserialize)]
pub struct SeriesKeyResponse {
    pub name: String,
    pub labels: BTreeMap<String, String>,
    pub activity: Option<u64>,
}

#[serde_with::serde_as]
#[derive(Debug, Clone, Deserialize)]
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

#[derive(Debug, Clone, Deserialize)]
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
#[derive(Debug, Clone, Deserialize)]
pub struct ObservationResponse {
    pub step: u64,
    #[serde_as(as = "NonFiniteAsText")]
    pub value: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricBucketsResponse {
    pub series: Vec<SeriesBucketsResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeriesBucketsResponse {
    #[serde(flatten)]
    pub key: SeriesKeyResponse,
    pub buckets: Vec<MetricBucketResponse>,
}

/// The points of a series between two steps, summed up for a chart.
#[derive(Debug, Clone, Deserialize)]
pub struct MetricBucketResponse {
    pub first_step: u64,
    pub last_step: u64,
    pub last_time_ms: Option<i64>,
    pub points: u64,
    /// `None` when no value of the bucket is finite.
    pub finite: Option<FiniteValuesResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FiniteValuesResponse {
    pub points: u64,
    pub lowest: f64,
    pub highest: f64,
    pub average: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricPointsResponse {
    pub series: Vec<SeriesPointsResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeriesPointsResponse {
    #[serde(flatten)]
    pub key: SeriesKeyResponse,
    pub points: Vec<MetricPointResponse>,
    /// Whether the range holds more points after these.
    pub has_more: bool,
}

#[serde_with::serde_as]
#[derive(Debug, Clone, Deserialize)]
pub struct MetricPointResponse {
    pub step: u64,
    pub time_ms: Option<i64>,
    #[serde_as(as = "NonFiniteAsText")]
    pub value: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MultipartUploadResponse {
    pub id: String,
    pub parts: Vec<PresignedUploadUrlResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PresignedArtifactFileUploadUrlsResponse {
    pub rel_path: String,
    pub urls: MultipartUploadResponse,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactCreationResponse {
    pub id: String,
    pub files: Vec<PresignedArtifactFileUploadUrlsResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PresignedArtifactFileUrlResponse {
    pub rel_path: String,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactDownloadResponse {
    pub files: Vec<PresignedArtifactFileUrlResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactResponse {
    pub id: String,
    pub created_at: String,
    pub name: String,
    pub kind: String,
    pub experiment_num: i32,
    pub manifest: Value,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactListResponse {
    pub items: Vec<ArtifactResponse>,
    pub total: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeleteExperimentArtifactResponse {
    pub id: String,
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExperimentLogResponse {
    pub running: bool,
    pub logs: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoadLogUrlResponse {
    pub url: String,
    pub size_header: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoadLogUrlsResponse {
    pub urls: Vec<LoadLogUrlResponse>,
    pub size: u64,
}
