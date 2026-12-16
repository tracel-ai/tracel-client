use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct QueuedJobResponse {
    pub job_id: String,
    pub compute_provider_group_id: String,
    /// The project-scoped job number, or `None` from a server that does not send it.
    #[serde(default)]
    pub job_num: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProjectJobsResponse {
    pub jobs: Vec<ProjectJobResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProjectJobResponse {
    pub job_num: i32,
    pub job_project_version: String,
    pub job_command: String,
    pub status: JobStatus,
    pub execution_context: Option<ExecutionContextResponse>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct JobResponse {
    pub job_num: i32,
    pub compute_provider_id: Option<i32>,
    pub job_project: JobProjectResponse,
    pub job_project_version: String,
    pub job_command: String,
    pub status: JobStatus,
    pub status_message: String,
    pub execution_context: Option<ExecutionContextResponse>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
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
pub enum JobStatus {
    New,
    Running,
    PendingCancellation,
    Completed,
    Failed,
    Cancelled,
    /// A status this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct JobProjectResponse {
    pub project_name: String,
    pub namespace_name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum ExecutionContextResponse {
    SelfManaged { compute_provider_name: String },
}

/// A page of a job's log, in line order.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct JobLogResponse {
    pub lines: Vec<JobLogLine>,
    /// More lines lie past the page in the direction it was read.
    pub has_more: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct JobLogLine {
    /// The line's number in the job's log, counted from 0.
    pub seq: u64,
    pub stream: JobLogStream,
    pub emitted_at: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobLogStream {
    Stdout,
    Stderr,
}

/// A message of a job's live log WebSocket.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum JobLogStreamMessage {
    /// Lines the job's compute provider sent, in order.
    Lines(Vec<JobLogLine>),
}
