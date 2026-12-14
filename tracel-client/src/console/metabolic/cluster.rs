use super::{
    MetabolicNodeResponse, MetabolicProgramResponse,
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
}
