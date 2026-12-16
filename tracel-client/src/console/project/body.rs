use serde::Serialize;

use super::request::{ProjectType, Visibility};

#[derive(Serialize, Clone, Debug)]
pub struct CreateProjectRequest {
    pub name: String,
    pub description: Option<String>,
    pub visibility: Visibility,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_type: Option<ProjectType>,
}
