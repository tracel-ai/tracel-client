use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::request::{ProjectType, Visibility};

#[derive(Serialize, Deserialize, Debug)]
pub struct ProjectResponse {
    pub project_name: String,
    pub namespace_name: String,
    pub namespace_type: String,
    pub description: String,
    pub created_by: String,
    #[serde(default)]
    pub created_at: String,
    pub visibility: Visibility,
    /// `Mlops` when the Tracel Console tells none, since it made only those before it had types.
    #[serde(default)]
    pub project_type: ProjectType,
}

pub type ProjectListResponse = Vec<ProjectResponse>;

#[derive(Debug, Serialize, Deserialize)]
pub struct CodeUploadUrlsResponse {
    pub id: String,
    pub digest: String,
    pub urls: Option<HashMap<String, String>>,
}
