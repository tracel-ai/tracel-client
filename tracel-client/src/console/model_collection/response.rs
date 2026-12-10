use serde::{Deserialize, Serialize};

use crate::console::model::response::CreatedByUserResponse;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModelCollectionResponse {
    pub id: String,
    pub project_id: i32,
    /// The collection's identifier in URLs, derived from its name.
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub created_by: CreatedByUserResponse,
    pub created_at: String,
    pub model_count: u64,
}

/// A page of model collections.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModelCollectionPageResponse {
    pub items: Vec<ModelCollectionResponse>,
    pub total: u64,
    /// Zero-based page number.
    pub page: u32,
    pub per_page: u32,
}

/// The collection a model belongs to.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModelCollectionReferenceResponse {
    pub slug: String,
    pub name: String,
}
