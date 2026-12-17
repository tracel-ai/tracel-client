use serde::Serialize;
use serde_json::json;

use super::{
    IssuedMetabolicNodeEnrollmentTokenResponse, MetabolicClusterKeyResponse,
    MetabolicListedNodeBenchResponse, MetabolicNodeBenchResponse,
    MetabolicNodeBenchWithReportResponse, MetabolicNodeResponse, MetabolicProgramResponse,
    MintedMetabolicClusterKeyResponse,
    enrollment_token::IssueEnrollmentTokenRequest,
    key::{KeyListResponse, MintKeyRequest},
    response::{MetabolicClusterResponse, MetabolicNodeListResponse, MetabolicProgramListResponse},
};
use crate::{
    ClientError,
    console::{Client, PageRequest, PageResponse, page::append_page},
    transport::ApiTransport,
};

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

        Ok(cluster.map(|cluster| MetabolicCluster::of(self, namespace, project_name, cluster)))
    }

    /// Finds the project's Metabolic cluster, creating it, named after the project, when the
    /// project holds none. The Tracel Console refuses a project that is not a Metabolic one.
    ///
    /// The client must be logged in before calling this method.
    pub fn create_metabolic_cluster(
        &self,
        namespace: &str,
        project_name: &str,
    ) -> Result<MetabolicCluster, ClientError> {
        let cluster: MetabolicClusterResponse = self.transport.post_json(
            format!("projects/{namespace}/{project_name}/metabolic-clusters"),
            None::<()>,
        )?;

        Ok(MetabolicCluster::of(self, namespace, project_name, cluster))
    }
}

impl MetabolicCluster {
    fn of(
        client: &Client,
        namespace: &str,
        project_name: &str,
        cluster: MetabolicClusterResponse,
    ) -> Self {
        Self {
            transport: client.transport.clone(),
            path: format!(
                "projects/{namespace}/{project_name}/metabolic-clusters/{}",
                cluster.name
            ),
            cluster,
        }
    }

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

    /// Issues a token that lets one machine join the cluster as the node `node_name`, for
    /// 15 minutes. The token's secret is in the answer and nowhere else.
    pub fn issue_node_enrollment_token(
        &self,
        node_name: &str,
    ) -> Result<IssuedMetabolicNodeEnrollmentTokenResponse, ClientError> {
        self.transport.post_json(
            format!("{}/node-enrollment-tokens", self.path),
            Some(IssueEnrollmentTokenRequest { node_name }),
        )
    }

    /// Renames the node with id `node_id`. No other node that has not been revoked may hold
    /// the name.
    pub fn rename_node(&self, node_id: &str, name: &str) -> Result<(), ClientError> {
        #[derive(Serialize)]
        struct Rename<'a> {
            name: &'a str,
        }
        self.transport.put(
            format!("{}/nodes/{node_id}/name", self.path),
            Some(Rename { name }),
        )
    }

    /// Revokes the node with id `node_id`, for good. Its tunnel closes at once, which ends the
    /// replies it is writing.
    pub fn revoke_node(&self, node_id: &str) -> Result<(), ClientError> {
        self.transport
            .delete(format!("{}/nodes/{node_id}", self.path))
    }

    /// Asks the node with id `node_id` to move to the newest release published for its
    /// platform, once the replies it is writing have ended. Answers the cluster's nodes as they
    /// are after the change.
    pub fn upgrade_node(&self, node_id: &str) -> Result<Vec<MetabolicNodeResponse>, ClientError> {
        self.change_nodes(json!({
            "nodes": [],
            "nodes_to_upgrade": [node_id],
            "nodes_to_revoke": [],
        }))
    }

    /// Takes every program off the cards of `node`, which keeps the role it has. Answers the
    /// cluster's nodes as they are after the change.
    pub fn unload_node(
        &self,
        node: &MetabolicNodeResponse,
    ) -> Result<Vec<MetabolicNodeResponse>, ClientError> {
        self.change_nodes(json!({
            "nodes": [{
                "node_id": node.id,
                "expected_generation": null,
                "controller_node_id": node.controller_node_id,
                "groups": [],
            }],
            "nodes_to_upgrade": [],
            "nodes_to_revoke": [],
        }))
    }

    fn change_nodes(
        &self,
        changes: serde_json::Value,
    ) -> Result<Vec<MetabolicNodeResponse>, ClientError> {
        self.transport
            .patch_json(format!("{}/nodes", self.path), Some(changes))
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

    /// Orders a bench of the node with id `node_id`: the node lets its replies in progress end,
    /// measures the programs it holds and sends its report. The bench answered is the order,
    /// which the node has not taken yet.
    ///
    /// The Tracel Console refuses a node that was revoked, that is not connected, or that
    /// already has a bench under way.
    pub fn start_bench(&self, node_id: &str) -> Result<MetabolicNodeBenchResponse, ClientError> {
        self.transport
            .post_json(format!("{}/nodes/{node_id}/benches", self.path), None::<()>)
    }

    /// Lists a page of the cluster's benches, newest first, without their reports. `page` is
    /// 0-based, and the Tracel Console holds at most 50 benches in one.
    pub fn benches(
        &self,
        page: PageRequest,
    ) -> Result<PageResponse<MetabolicListedNodeBenchResponse>, ClientError> {
        let mut url = self.transport.join(&format!("{}/benches", self.path));
        append_page(page, &mut url);

        self.transport.get_json(url)
    }

    /// Reads the bench with id `bench_id`, with its report once the report arrived.
    pub fn bench(
        &self,
        bench_id: &str,
    ) -> Result<MetabolicNodeBenchWithReportResponse, ClientError> {
        self.transport
            .get_json(format!("{}/benches/{bench_id}", self.path))
    }
}
