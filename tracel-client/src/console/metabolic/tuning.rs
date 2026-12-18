use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a node learned by measuring the kernels of a program on some cards, so that the next
/// load of that program on those cards starts without measuring again. The Tracel Console
/// keeps it for the whole organization, and the cluster's programs that a load built it for
/// are the ones that list it.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicTuningResponse {
    pub id: String,
    /// The release of the node program that recorded it, such as `0.3.4`.
    pub node_version: String,
    /// The identity of the program it was recorded for, such as `5f1c9a0e7b3d2c48`.
    pub program: String,
    /// The identity cubecl gives each card it was built on, such as
    /// `cuda_ptx-sm89_NVIDIA-GeForce-RTX-4060_par24`.
    pub hardware: Vec<String>,
    /// The engine's description of the program it was built for, as recorded. The client gives
    /// it no type.
    pub described: Value,
    /// The id of the node that recorded it, which may belong to another cluster.
    pub tuned_by: String,
    /// When it was recorded, as RFC 3339.
    pub tuned_at: String,
    /// The size of its tunes, gzipped.
    pub tunes_bytes: u64,
    /// The ids of the cluster's programs whose remembered loads built it.
    pub built_by: Vec<String>,
    /// The instances of the cluster whose last load built it.
    pub loaded_by: Vec<TuningInstanceResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TuningInstanceResponse {
    pub node_id: String,
    pub instance_id: String,
    pub program_id: String,
}

#[derive(Deserialize)]
pub struct TuningListResponse {
    pub tuned_programs: Vec<MetabolicTuningResponse>,
}
