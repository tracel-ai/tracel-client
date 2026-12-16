use serde::Serialize;

use crate::console::PageRequest;

#[derive(Debug, Serialize, Clone)]
pub struct QueryPageBody {
    pub page: u32,
    pub per_page: u32,
}

impl From<PageRequest> for QueryPageBody {
    fn from(page: PageRequest) -> Self {
        Self {
            page: page.page,
            per_page: page.limit,
        }
    }
}
