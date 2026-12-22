use std::fmt::Display;

use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use super::{
    IssuedMetabolicNodeEnrollmentTokenResponse, MetabolicClusterKeyResponse,
    MetabolicListedNodeBenchResponse, MetabolicLogPageResponse, MetabolicLogQuery,
    MetabolicNodeBenchResponse, MetabolicNodeBenchWithReportResponse,
    MetabolicNodeEnrollmentTokenResponse, MetabolicNodeResponse, MetabolicProgramResponse,
    MetabolicTuningResponse, MintedMetabolicClusterKeyResponse,
    enrollment_token::IssueEnrollmentTokenRequest,
    key::{KeyListResponse, MintKeyRequest},
    node::MetabolicNodeListResponse,
    program::MetabolicProgramListResponse,
    tuning::TuningListResponse,
};
use crate::{
    ClientError,
    console::{Client, PageRequest, PageResponse, page::append_page},
    transport::ApiTransport,
};

#[derive(Deserialize, Clone, Debug)]
pub struct MetabolicClusterResponse {
    pub name: String,
    pub url: String,
    /// The group the cluster's log is kept in. The Tracel Console makes it when the first node
    /// writes to it, so a cluster that no node has written to has none.
    pub inference_group: Option<String>,
}

/// A project's Metabolic cluster, found once with [`Client::metabolic_cluster`], through which
/// its nodes, programs, keys, benches, log and tunings are read and changed.
#[derive(Clone, Debug)]
pub struct MetabolicCluster {
    transport: ApiTransport,
    project_path: String,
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
        let cluster = read_cluster(
            &self.transport,
            &format!("projects/{namespace}/{project_name}"),
        )?;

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
            project_path: format!("projects/{namespace}/{project_name}"),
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
            .get_json(self.route("nodes"))
            .map(|list: MetabolicNodeListResponse| list.nodes)
    }

    /// Issues a token that lets one machine join the cluster as the node `node_name`, for
    /// 15 minutes. The token's secret is in the answer and nowhere else.
    pub fn issue_node_enrollment_token(
        &self,
        node_name: &str,
    ) -> Result<IssuedMetabolicNodeEnrollmentTokenResponse, ClientError> {
        self.transport.post_json(
            self.route("node-enrollment-tokens"),
            Some(IssueEnrollmentTokenRequest { node_name }),
        )
    }

    /// Reads the enrollment token with id `token_id`: whether a machine redeemed it, and the
    /// node that machine became.
    pub fn node_enrollment_token(
        &self,
        token_id: &str,
    ) -> Result<MetabolicNodeEnrollmentTokenResponse, ClientError> {
        self.transport
            .get_json(self.route(format_args!("node-enrollment-tokens/{token_id}")))
    }

    /// Renames the node with id `node_id`. No other node that has not been revoked may hold
    /// the name.
    pub fn rename_node(&self, node_id: &str, name: &str) -> Result<(), ClientError> {
        #[derive(Serialize)]
        struct Rename<'a> {
            name: &'a str,
        }
        self.transport.put(
            self.route(format_args!("nodes/{node_id}/name")),
            Some(Rename { name }),
        )
    }

    /// Revokes the node with id `node_id`, for good. Its tunnel closes at once, which ends the
    /// replies it is writing.
    pub fn revoke_node(&self, node_id: &str) -> Result<(), ClientError> {
        self.transport
            .delete(self.route(format_args!("nodes/{node_id}")))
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
            .patch_json(self.route("nodes"), Some(changes))
            .map(|list: MetabolicNodeListResponse| list.nodes)
    }

    /// Lists the cluster's programs, oldest first.
    pub fn programs(&self) -> Result<Vec<MetabolicProgramResponse>, ClientError> {
        self.transport
            .get_json(self.route("programs"))
            .map(|list: MetabolicProgramListResponse| list.programs)
    }

    /// Lists the cluster's keys, revoked and expired ones included, without their secrets.
    pub fn keys(&self) -> Result<Vec<MetabolicClusterKeyResponse>, ClientError> {
        self.transport
            .get_json(self.route("keys"))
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
            self.route("keys"),
            Some(MintKeyRequest { name, expires_at }),
        )
    }

    /// Revokes the key with id `key_id`, so that the cluster refuses it from then on.
    pub fn revoke_key(&self, key_id: &str) -> Result<(), ClientError> {
        self.transport
            .delete(self.route(format_args!("keys/{key_id}")))
    }

    /// Orders a bench of the node with id `node_id`: the node lets its replies in progress end,
    /// measures the programs it holds and sends its report. The bench answered is the order,
    /// which the node has not taken yet.
    ///
    /// The Tracel Console refuses a node that was revoked, that is not connected, or that
    /// already has a bench under way.
    pub fn start_bench(&self, node_id: &str) -> Result<MetabolicNodeBenchResponse, ClientError> {
        self.transport.post_json(
            self.route(format_args!("nodes/{node_id}/benches")),
            None::<()>,
        )
    }

    /// Lists a page of the cluster's benches, newest first, without their reports. `page` is
    /// 0-based, and the Tracel Console holds at most 50 benches in one.
    pub fn benches(
        &self,
        page: PageRequest,
    ) -> Result<PageResponse<MetabolicListedNodeBenchResponse>, ClientError> {
        let mut url = self.transport.join(&self.route("benches"));
        append_page(page, &mut url);

        self.transport.get_json(url)
    }

    /// Reads the bench with id `bench_id`, with its report once the report arrived.
    pub fn bench(
        &self,
        bench_id: &str,
    ) -> Result<MetabolicNodeBenchWithReportResponse, ClientError> {
        self.transport
            .get_json(self.route(format_args!("benches/{bench_id}")))
    }

    /// Reads a page of the cluster's log, newest line first. The page is empty when the
    /// cluster has no log: no node has written to it yet, since the Tracel Console makes the
    /// log when a node first writes, or the Tracel Console has the logs of the organization
    /// turned off.
    pub fn logs(&self, query: &MetabolicLogQuery) -> Result<MetabolicLogPageResponse, ClientError> {
        let Some(group) = self.inference_group()? else {
            return Ok(MetabolicLogPageResponse::empty());
        };
        self.transport.post_json(
            format!("{}/inference-groups/{group}/logs/query", self.project_path),
            Some(query),
        )
    }

    /// Lists the tunings that a load of the cluster's programs built, newest first. Each is
    /// kept for the whole organization, so the clusters of an organization share them.
    pub fn tunings(&self) -> Result<Vec<MetabolicTuningResponse>, ClientError> {
        self.transport
            .get_json(self.route("tuned-programs"))
            .map(|list: TuningListResponse| list.tuned_programs)
    }

    /// Downloads the tunes of the tuning with id `tuning_id`: the SQLite database of cubecl's
    /// tunes.
    pub fn download_tuning(&self, tuning_id: Uuid) -> Result<Vec<u8>, ClientError> {
        self.transport
            .get_bytes(self.route(format_args!("tuned-programs/{tuning_id}/tunes")))
    }

    /// Deletes the tuning with id `tuning_id` for every cluster of the organization. A node
    /// that still holds its tunes sends them again after its next load.
    pub fn delete_tuning(&self, tuning_id: Uuid) -> Result<(), ClientError> {
        self.transport
            .delete(self.route(format_args!("tuned-programs/{tuning_id}")))
    }

    fn route(&self, tail: impl Display) -> String {
        format!(
            "{}/metabolic-clusters/{}/{tail}",
            self.project_path, self.cluster.name
        )
    }

    /// The group the cluster's log is kept in. The handle read the cluster before a node may
    /// have written to it, so a cluster found without a group is read again.
    fn inference_group(&self) -> Result<Option<String>, ClientError> {
        match &self.cluster.inference_group {
            Some(group) => Ok(Some(group.clone())),
            None => Ok(read_cluster(&self.transport, &self.project_path)?
                .and_then(|cluster| cluster.inference_group)),
        }
    }
}

fn read_cluster(
    transport: &ApiTransport,
    project_path: &str,
) -> Result<Option<MetabolicClusterResponse>, ClientError> {
    transport.get_json(format!("{project_path}/metabolic-cluster"))
}
