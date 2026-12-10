pub mod request;
pub mod response;

use reqwest::Url;

use crate::{
    ClientError,
    console::Client,
    console::model_collection::{
        request::{
            CreateModelCollectionRequest, ModelCollectionPageQuery, MoveModelToCollectionRequest,
            UpdateModelCollectionRequest,
        },
        response::{ModelCollectionPageResponse, ModelCollectionResponse},
    },
};

impl Client {
    /// Creates a model collection in the project.
    ///
    /// The client must be logged in before calling this method.
    pub fn create_model_collection(
        &self,
        namespace: &str,
        project_name: &str,
        req: CreateModelCollectionRequest,
    ) -> Result<ModelCollectionResponse, ClientError> {
        self.transport.post_json(
            format!("projects/{namespace}/{project_name}/model-collections"),
            Some(req),
        )
    }

    /// Lists a page of the project's model collections. `page` is 0-based.
    ///
    /// The client must be logged in before calling this method.
    pub fn list_model_collections(
        &self,
        namespace: &str,
        project_name: &str,
        query: &ModelCollectionPageQuery,
    ) -> Result<ModelCollectionPageResponse, ClientError> {
        let mut url = self.transport.join(&format!(
            "projects/{namespace}/{project_name}/model-collections"
        ));
        append_page_query(query, &mut url);

        self.transport.get_json(url)
    }

    /// Gets a model collection by its slug.
    ///
    /// The client must be logged in before calling this method.
    pub fn get_model_collection(
        &self,
        namespace: &str,
        project_name: &str,
        collection_slug: &str,
    ) -> Result<ModelCollectionResponse, ClientError> {
        self.transport.get_json(format!(
            "projects/{namespace}/{project_name}/model-collections/{collection_slug}"
        ))
    }

    /// Replaces a collection's name and description. A `None` description clears it, and a new
    /// name gives the collection a new slug.
    ///
    /// The client must be logged in before calling this method.
    pub fn update_model_collection(
        &self,
        namespace: &str,
        project_name: &str,
        collection_slug: &str,
        req: UpdateModelCollectionRequest,
    ) -> Result<ModelCollectionResponse, ClientError> {
        self.transport.put_json(
            format!("projects/{namespace}/{project_name}/model-collections/{collection_slug}"),
            Some(req),
        )
    }

    /// Deletes a collection. Its models stay in the project, outside any collection.
    ///
    /// The client must be logged in before calling this method.
    pub fn delete_model_collection(
        &self,
        namespace: &str,
        project_name: &str,
        collection_slug: &str,
    ) -> Result<(), ClientError> {
        self.transport.delete(format!(
            "projects/{namespace}/{project_name}/model-collections/{collection_slug}"
        ))
    }

    /// Puts a model in a collection, taking it out of the one it was in.
    ///
    /// The client must be logged in before calling this method.
    pub fn move_model_to_collection(
        &self,
        namespace: &str,
        project_name: &str,
        model_name: &str,
        collection_slug: &str,
    ) -> Result<(), ClientError> {
        self.transport.put(
            format!("projects/{namespace}/{project_name}/models/{model_name}/collection"),
            Some(MoveModelToCollectionRequest {
                collection_slug: collection_slug.to_string(),
            }),
        )
    }

    /// Takes a model out of its collection, leaving it in the project.
    ///
    /// The client must be logged in before calling this method.
    pub fn remove_model_from_collection(
        &self,
        namespace: &str,
        project_name: &str,
        model_name: &str,
    ) -> Result<(), ClientError> {
        self.transport.delete(format!(
            "projects/{namespace}/{project_name}/models/{model_name}/collection"
        ))
    }
}

fn append_page_query(query: &ModelCollectionPageQuery, url: &mut Url) {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url_after(query: &ModelCollectionPageQuery) -> Url {
        let mut url = Url::parse("http://localhost/api/v1/model-collections").unwrap();
        append_page_query(query, &mut url);
        url
    }

    #[test]
    fn an_empty_query_adds_no_pairs() {
        assert_eq!(
            url_after(&ModelCollectionPageQuery::default()).query(),
            None
        );
    }

    #[test]
    fn only_the_pairs_with_a_value_are_sent() {
        let url = url_after(&ModelCollectionPageQuery {
            page: Some(2),
            limit: None,
            search: Some("vision models".to_string()),
        });
        assert_eq!(url.query(), Some("page=2&search=vision+models"));
    }
}
