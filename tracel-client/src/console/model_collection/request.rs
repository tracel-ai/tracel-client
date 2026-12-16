use serde::Serialize;

use crate::console::PageRequest;

/// Create a model collection in a project.
#[derive(Serialize, Clone, Debug)]
pub struct CreateModelCollectionRequest {
    pub name: String,
    pub description: Option<String>,
}

/// Replace a model collection's name and description.
#[derive(Serialize, Clone, Debug)]
pub struct UpdateModelCollectionRequest {
    pub name: String,
    /// `None` is sent as null, which clears the description.
    pub description: Option<String>,
}

/// Put a model in a collection.
#[derive(Serialize, Clone, Debug)]
pub struct MoveModelToCollectionRequest {
    pub collection_slug: String,
}

/// Which page of a project's model collections to list.
#[derive(Clone, Debug)]
pub struct ModelCollectionPageQuery {
    /// The server clamps the page size to 1..=100.
    pub page: PageRequest,
    /// Keep only the collections whose name matches.
    pub search: Option<String>,
}
