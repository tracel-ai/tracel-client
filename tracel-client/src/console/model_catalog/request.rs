/// Which page of a project's model catalog to list.
#[derive(Default, Clone, Debug)]
pub struct ModelCatalogPageQuery {
    /// Zero-based page number.
    pub page: Option<u32>,
    /// Page size, which the server clamps to 1..=100 and defaults to 10.
    pub limit: Option<u32>,
    /// Keep only the entries whose name matches.
    pub search: Option<String>,
    /// Include each model's newest ready version.
    pub with_newest_ready_version: bool,
}
