use super::{
    MetabolicClusterKeyResponse, MetabolicNodeResponse, MetabolicProgramResponse,
    MintedMetabolicClusterKeyResponse,
    key::{KeyListResponse, MintKeyRequest},
    response::{MetabolicClusterResponse, MetabolicNodeListResponse, MetabolicProgramListResponse},
};
use crate::{ClientError, console::Client, transport::ApiTransport};

/// A project's Metabolic cluster, found once with [`Client::metabolic_cluster`], through which
/// its nodes and programs are read.
#[derive(Clone, Debug)]
pub struct MetabolicCluster {
    transport: ApiTransport,
    path: String,
    cluster: MetabolicClusterResponse,
}

impl Client {
    /// Finds the project's Metabolic cluster, or `None` when the project holds none.
    ///
    /// The client must be logged in before calling this method.
    pub fn metabolic_cluster(
        &self,
        namespace: &str,
        project_name: &str,
    ) -> Result<Option<MetabolicCluster>, ClientError> {
        let cluster: Option<MetabolicClusterResponse> = self.transport.get_json(format!(
            "projects/{namespace}/{project_name}/metabolic-cluster"
        ))?;

        Ok(cluster.map(|cluster| MetabolicCluster {
            transport: self.transport.clone(),
            path: format!(
                "projects/{namespace}/{project_name}/metabolic-clusters/{}",
                cluster.name
            ),
            cluster,
        }))
    }
}

impl MetabolicCluster {
    pub fn name(&self) -> &str {
        &self.cluster.name
    }

    /// The OpenAI-compatible URL the cluster serves at.
    pub fn url(&self) -> &str {
        &self.cluster.url
    }

    /// Lists the cluster's nodes, each with the model instances placed on its cards.
    pub fn nodes(&self) -> Result<Vec<MetabolicNodeResponse>, ClientError> {
        self.transport
            .get_json(format!("{}/nodes", self.path))
            .map(|list: MetabolicNodeListResponse| list.nodes)
    }

    /// Lists the cluster's programs, oldest first.
    pub fn programs(&self) -> Result<Vec<MetabolicProgramResponse>, ClientError> {
        self.transport
            .get_json(format!("{}/programs", self.path))
            .map(|list: MetabolicProgramListResponse| list.programs)
    }

    /// Lists the cluster's keys, revoked and expired ones included, without their secrets.
    pub fn keys(&self) -> Result<Vec<MetabolicClusterKeyResponse>, ClientError> {
        self.transport
            .get_json(format!("{}/keys", self.path))
            .map(|list: KeyListResponse| list.keys)
    }

    /// Creates a key named `name` that stops opening the cluster at `expires_at`, an RFC 3339
    /// time, or never when it is `None`. The key's secret is in the answer and nowhere else.
    ///
    /// The Tracel Console refuses the call to an API key or a job token: only a login may
    /// create a key.
    pub fn create_key(
        &self,
        name: &str,
        expires_at: Option<&str>,
    ) -> Result<MintedMetabolicClusterKeyResponse, ClientError> {
        self.transport.post_json(
            format!("{}/keys", self.path),
            Some(MintKeyRequest { name, expires_at }),
        )
    }

    /// Revokes the key with id `key_id`, so that the cluster refuses it from then on.
    pub fn revoke_key(&self, key_id: &str) -> Result<(), ClientError> {
        self.transport
            .delete(format!("{}/keys/{key_id}", self.path))
    }
}
