use serde::{Deserialize, Serialize};

use crate::console::PageRequest;

/// Which page of a project's experiments to list, and in what order.
#[derive(Debug, Clone)]
pub struct ListExperimentsQuery {
    pub page: PageRequest,
    /// Sort fields in `field` or `field,asc` / `field,desc` form.
    pub sort: Vec<String>,
}

/// Query parameters for one metric series.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricAggregatedQuery {
    pub metric: String,
    pub max_points: i64,
    pub downsampling_factor: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSummaryQuery {
    pub metric: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevelRequest {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// A metadata filter for experiment logs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MetadataFilterRequest {
    Equals { key: String, value: String },
    NotEquals { key: String, value: String },
    Exists { key: String },
}

/// Filters and pagination for querying experiment logs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExperimentLogQueryRequest {
    /// Return entries after this sequence, oldest first; ignores time range and offset.
    pub after: Option<u64>,
    /// Start of the time range as a timestamp string.
    pub from: Option<String>,
    /// End of the time range as a timestamp string.
    pub to: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub levels: Option<Vec<LogLevelRequest>>,
    pub search: Option<String>,
    #[serde(default)]
    pub metadata_filters: Vec<MetadataFilterRequest>,
}
