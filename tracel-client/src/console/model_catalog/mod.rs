pub mod request;
pub mod response;

use reqwest::Url;

use crate::{
    ClientError,
    console::Client,
    console::model_catalog::{
        request::ModelCatalogPageQuery,
        response::{ModelCatalogModelPageResponse, ModelCatalogPageResponse},
    },
};

impl Client {
    /// Lists a page of the project's catalog: its collections, then its models in no collection.
    /// `page` is 0-based, and `search` matches collection names and those models' names.
    ///
    /// The client must be logged in before calling this method.
    pub fn list_model_catalog(
        &self,
        namespace: &str,
        project_name: &str,
        query: &ModelCatalogPageQuery,
    ) -> Result<ModelCatalogPageResponse, ClientError> {
        let mut url = self.transport.join(&format!(
            "projects/{namespace}/{project_name}/model-catalog"
        ));
        append_page_query(query, &mut url);

        self.transport.get_json(url)
    }

    /// Lists a page of one collection's models. `page` is 0-based.
    ///
    /// The client must be logged in before calling this method.
    pub fn list_model_collection_models(
        &self,
        namespace: &str,
        project_name: &str,
        collection_slug: &str,
        query: &ModelCatalogPageQuery,
    ) -> Result<ModelCatalogModelPageResponse, ClientError> {
        let mut url = self.transport.join(&format!(
            "projects/{namespace}/{project_name}/model-collections/{collection_slug}/models"
        ));
        append_page_query(query, &mut url);

        self.transport.get_json(url)
    }
}

fn append_page_query(query: &ModelCatalogPageQuery, url: &mut Url) {
    if let Some(page) = query.page {
        url.query_pairs_mut().append_pair("page", &page.to_string());
    }
    if let Some(limit) = query.limit {
        url.query_pairs_mut()
            .append_pair("limit", &limit.to_string());
    }
    if let Some(search) = &query.search {
        url.query_pairs_mut().append_pair("search", search);
    }
    if query.with_newest_ready_version {
        url.query_pairs_mut()
            .append_pair("with_newest_ready_version", "true");
    }
}
