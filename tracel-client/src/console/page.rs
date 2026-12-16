use reqwest::Url;
use serde::{Deserialize, Serialize};

/// Which page of a list to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    /// The page's number, counted from 0.
    pub page: u32,
    /// The most items the page holds.
    pub limit: u32,
}

/// A page of a list.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PageResponse<T> {
    pub items: Vec<T>,
    /// How many items the whole list holds, or `None` when the Tracel Console does not count
    /// them. The datasets routes send it as `total_count`.
    #[serde(alias = "total_count")]
    pub total: Option<u64>,
}

pub fn append_page(page: PageRequest, url: &mut Url) {
    url.query_pairs_mut()
        .append_pair("page", &page.page.to_string())
        .append_pair("limit", &page.limit.to_string());
}
