use serde::{Deserialize, Serialize};

use crate::console::{
    model::response::{CreatedByUserResponse, ModelAliasResponse},
    model_collection::response::ModelCollectionResponse,
};

/// One entry of a project's model catalog: a collection, or a model in no collection.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ModelCatalogEntryResponse {
    Collection(ModelCollectionResponse),
    Model(ModelCatalogModelResponse),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModelCatalogModelResponse {
    pub id: String,
    pub project_id: i32,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub created_by: CreatedByUserResponse,
    pub created_at: String,
    pub version_count: u64,
    /// The highest published version number, or `None` when the model has no versions yet.
    pub latest_version: Option<u32>,
    pub aliases: Vec<ModelAliasResponse>,
    /// Set only when the query asked for it; `None` also when no version is ready.
    pub newest_ready_version: Option<ModelCatalogVersionResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModelCatalogVersionResponse {
    pub id: String,
    pub version: u32,
    pub digest: String,
    pub size: u64,
    pub created_at: String,
    pub metadata: serde_json::Value,
}

/// A page of catalog entries: the project's collections, then its models in no collection.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModelCatalogPageResponse {
    pub items: Vec<ModelCatalogEntryResponse>,
    pub total: u64,
    /// Zero-based page number.
    pub page: u32,
    pub per_page: u32,
}

/// A page of the models of one collection.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModelCatalogModelPageResponse {
    pub items: Vec<ModelCatalogModelResponse>,
    pub total: u64,
    /// Zero-based page number.
    pub page: u32,
    pub per_page: u32,
}
