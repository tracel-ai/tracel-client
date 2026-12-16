pub mod response;

use crate::{
    ClientError,
    console::{
        Client,
        compute::response::{
            ComputeProviderGroupsResponse, ComputeProviderResponse, ComputeProvidersResponse,
        },
    },
};

impl Client {
    /// The route prefix of `namespace`'s compute resources: the caller's own, or an
    /// organization's.
    fn compute_owner(&self, namespace: &str) -> String {
        if namespace == self.user().namespace {
            "user".to_string()
        } else {
            format!("organizations/{namespace}")
        }
    }

    /// List the compute providers of `namespace`, the caller's own or one of their
    /// organizations.
    ///
    /// The client must be logged in before calling this method.
    pub fn list_compute_providers(
        &self,
        namespace: &str,
    ) -> Result<ComputeProvidersResponse, ClientError> {
        self.transport.get_json(format!(
            "{}/compute-providers",
            self.compute_owner(namespace)
        ))
    }

    /// Get a compute provider of `namespace` by its name.
    ///
    /// The client must be logged in before calling this method.
    pub fn get_compute_provider(
        &self,
        namespace: &str,
        compute_provider_name: &str,
    ) -> Result<ComputeProviderResponse, ClientError> {
        self.transport.get_json(format!(
            "{}/compute-providers/{compute_provider_name}",
            self.compute_owner(namespace)
        ))
    }

    /// List the compute provider groups of `namespace`, each with its providers.
    ///
    /// The client must be logged in before calling this method.
    pub fn list_compute_provider_groups(
        &self,
        namespace: &str,
    ) -> Result<ComputeProviderGroupsResponse, ClientError> {
        self.transport.get_json(format!(
            "{}/compute-provider-groups",
            self.compute_owner(namespace)
        ))
    }
}
