use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A model version and the settings it is served with, under the model name clients call.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicProgramResponse {
    pub id: String,
    pub name: String,
    /// `None` when the registry no longer knows the version.
    pub model_version: Option<ServedModelVersionResponse>,
    pub model_version_id: String,
    pub settings: Map<String, Value>,
    /// Whether a node holds the program, which then cannot be changed.
    pub in_use: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ServedModelVersionResponse {
    pub namespace: String,
    pub project: String,
    pub model_name: String,
    pub version: u32,
}

#[derive(Deserialize)]
pub struct MetabolicProgramListResponse {
    pub programs: Vec<MetabolicProgramResponse>,
}
