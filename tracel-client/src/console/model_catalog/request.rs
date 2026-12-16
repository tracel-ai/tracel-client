use crate::console::PageRequest;

/// Which page of a project's model catalog to list.
#[derive(Clone, Debug)]
pub struct ModelCatalogPageQuery {
    /// The server clamps the page size to 1..=100.
    pub page: PageRequest,
    /// Keep only the entries whose name matches.
    pub search: Option<String>,
    /// Include each model's newest ready version.
    pub with_newest_ready_version: bool,
}
