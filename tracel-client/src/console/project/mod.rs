pub mod request;
pub mod response;

mod body;

use crate::{
    ClientError,
    console::Client,
    console::project::{
        body::CreateProjectRequest,
        request::{ProjectType, PublishProjectVersionRequest, Visibility},
        response::{CodeUploadUrlsResponse, ProjectListResponse, ProjectResponse},
    },
};

impl Client {
    fn create_project(
        &self,
        project_name: &str,
        project_description: Option<&str>,
        visibility: Visibility,
        project_type: Option<ProjectType>,
        path: impl AsRef<str>,
    ) -> Result<ProjectResponse, ClientError> {
        let project_data = CreateProjectRequest {
            name: project_name.to_string(),
            description: project_description.map(|desc| desc.to_string()),
            visibility,
            project_type,
        };

        self.transport.post_json(path, Some(project_data))
    }

    /// Creates a project owned by the logged in user, of `project_type`, or of the type the
    /// Tracel Console makes when it is `None`.
    pub fn create_user_project(
        &self,
        project_name: &str,
        project_description: Option<&str>,
        visibility: Visibility,
        project_type: Option<ProjectType>,
    ) -> Result<ProjectResponse, ClientError> {
        self.create_project(
            project_name,
            project_description,
            visibility,
            project_type,
            "user/projects",
        )
    }

    pub fn get_project(
        &self,
        owner_name: &str,
        project_name: &str,
    ) -> Result<ProjectResponse, ClientError> {
        self.transport
            .get_json(format!("projects/{owner_name}/{project_name}"))
    }

    /// List the projects owned by a user namespace.
    ///
    /// Only the projects the caller is allowed to see are returned. Fails when the namespace
    /// does not exist.
    pub fn list_user_projects(&self, owner_name: &str) -> Result<ProjectListResponse, ClientError> {
        self.transport
            .get_json(format!("users/{owner_name}/projects"))
    }

    /// List the projects owned by an organization namespace.
    ///
    /// Only the projects the caller is allowed to see are returned. Fails when the namespace
    /// does not exist.
    pub fn list_organization_projects(
        &self,
        owner_name: &str,
    ) -> Result<ProjectListResponse, ClientError> {
        self.transport
            .get_json(format!("organizations/{owner_name}/projects"))
    }

    /// Creates a project owned by the organization `owner_name`, of `project_type`, or of the
    /// type the Tracel Console makes when it is `None`.
    pub fn create_organization_project(
        &self,
        owner_name: &str,
        project_name: &str,
        project_description: Option<&str>,
        visibility: Visibility,
        project_type: Option<ProjectType>,
    ) -> Result<ProjectResponse, ClientError> {
        self.create_project(
            project_name,
            project_description,
            visibility,
            project_type,
            format!("organizations/{owner_name}/projects"),
        )
    }

    /// Request presigned upload URLs for a new code version. The returned
    /// `urls` map is keyed by the binary target-triple string (e.g.
    /// `x86_64-unknown-linux-gnu`) for binaries, or `source.zip` for source.
    /// `urls` is `None` when a version with the same `digest` already exists.
    pub fn publish_project_version_urls(
        &self,
        owner_name: &str,
        project_name: &str,
        request: PublishProjectVersionRequest,
    ) -> Result<CodeUploadUrlsResponse, ClientError> {
        self.transport.post_json(
            format!("projects/{owner_name}/{project_name}/code/upload"),
            Some(request),
        )
    }

    pub fn complete_project_version_upload(
        &self,
        owner_name: &str,
        project_name: &str,
        code_version_id: &str,
    ) -> Result<(), ClientError> {
        self.transport.post(
            format!("projects/{owner_name}/{project_name}/code/{code_version_id}/complete"),
            None::<()>,
        )
    }
}
