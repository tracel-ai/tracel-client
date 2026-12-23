use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::metric::{MetricGoal, NonFiniteAsText};

#[derive(Debug, Serialize)]
pub struct ActivityMeterRequest {
    pub unit: Option<String>,
    pub total: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct ActivityRequest {
    pub id: u64,
    pub parent: Option<u64>,
    pub name: String,
    pub cancellable: bool,
    pub meter: Option<ActivityMeterRequest>,
    #[serde(default)]
    pub attributes: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub enum ActivityStatusRequest {
    Success,
    Abandoned,
    Failed,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum ActivityEventRequest {
    Started {
        activity: ActivityRequest,
    },
    Updated {
        id: u64,
        current: u64,
    },
    Message {
        id: u64,
        message: String,
    },
    Finished {
        id: u64,
        status: ActivityStatusRequest,
        message: Option<String>,
    },
}

#[derive(Debug, Serialize)]
pub struct TimedActivityEvent {
    #[serde(flatten)]
    pub event: ActivityEventRequest,
    /// When the event happened, as RFC 3339.
    pub timestamp: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputUsed {
    Artifact { artifact_id: String },
    Model { model_version_id: String },
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ExperimentCompletion {
    Success,
    Fail { reason: String },
}

#[derive(Debug, Serialize)]
pub struct MetricLog {
    pub name: String,
    pub value: f64,
}

/// What a metric is, whatever the labels and activity of its values. A later definition of the
/// same name replaces the whole of the earlier one.
#[derive(Debug, Serialize)]
pub struct MetricDefinition {
    pub name: String,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub goal: Option<MetricGoal>,
    /// Whether other metrics can be charted against this one, such as an epoch.
    pub axis: bool,
}

/// Values logged at one step. A later value of the same series at the same step replaces it.
#[derive(Debug, Serialize)]
pub struct MetricPoints {
    pub step: u64,
    #[serde(flatten)]
    pub values: MetricValues,
}

/// Values logged together. The name, the labels and the activity identify the series of each.
#[derive(Debug, Serialize)]
pub struct MetricValues {
    /// When the values were logged, in Unix milliseconds.
    pub time_ms: i64,
    pub labels: BTreeMap<String, String>,
    pub activity: Option<u64>,
    pub values: Vec<NamedMetricValue>,
}

#[serde_with::serde_as]
#[derive(Debug, Serialize)]
pub struct NamedMetricValue {
    pub name: String,
    #[serde_as(as = "NonFiniteAsText")]
    pub value: f64,
}

/// Severity of a [`LogEntry`], serialized as its lowercase name.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LogEntryLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// A structured log line sent over the experiment websocket.
#[derive(Debug, Serialize)]
pub struct LogEntry {
    /// RFC3339 / ISO-8601 timestamp (e.g. `2026-04-20T15:10:00Z`).
    pub timestamp: String,
    pub level: LogEntryLevel,
    pub message: String,
    pub metadata: serde_json::Map<String, serde_json::Value>,
    /// Id of the activity this line was emitted under, if any.
    #[serde(default)]
    pub activity: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ExperimentMessage {
    MetricsLog {
        epoch: usize,
        split: String,
        iteration: usize,
        items: Vec<MetricLog>,
        /// Id of the activity this sample was recorded under, if any.
        #[serde(default)]
        activity: Option<u64>,
    },
    MetricDefinitionLog {
        name: String,
        description: Option<String>,
        unit: Option<String>,
        higher_is_better: bool,
    },
    EpochSummaryLog {
        epoch: usize,
        split: String,
        best_metric_values: Vec<MetricLog>,
        /// Id of the activity this summary was recorded under, if any.
        #[serde(default)]
        activity: Option<u64>,
    },
    /// Scalar metric summary with no epoch axis.
    SummaryLog {
        items: Vec<MetricLog>,
        /// Id of the activity this summary was recorded under, if any.
        #[serde(default)]
        activity: Option<u64>,
    },
    MetricDefinitions {
        definitions: Vec<MetricDefinition>,
    },
    Metrics {
        records: Vec<MetricPoints>,
    },
    /// Values with no step, such as a final score. The last one of a series wins.
    Scalars {
        records: Vec<MetricValues>,
    },
    LogEntries(Vec<LogEntry>),
    Arguments(serde_json::Value),
    Config {
        value: serde_json::Value,
        name: String,
    },
    Attribute {
        key: String,
        value: serde_json::Value,
    },
    InputUsed(InputUsed),
    Activity(TimedActivityEvent),
    Error(String),
    ExperimentComplete(ExperimentCompletion),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ServerMessage {
    CancelRequested,
    ActivityCancelRequested { id: u64 },
}
