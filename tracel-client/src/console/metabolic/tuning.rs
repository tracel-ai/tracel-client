use std::io::Read;

use reqwest::header::CONTENT_ENCODING;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ClientError;

/// What a node learned by measuring the kernels of a program on some cards, so that the next
/// load of that program on those cards starts without measuring again. The Tracel Console
/// keeps it for the whole organization, and the cluster's programs that a load built it for
/// are the ones that list it.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicTuningResponse {
    pub id: String,
    /// The release of the node program that recorded it, such as `0.3.4`.
    pub node_version: String,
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
pub(super) struct TuningListResponse {
    pub tuned_programs: Vec<MetabolicTuningResponse>,
}

/// The body of the tunes `response` carries, un-gzipped when the Tracel Console sent it
/// gzipped, which it always does: the client's HTTP stack does not decode on its own.
pub(super) fn tunes_of(response: reqwest::blocking::Response) -> Result<Vec<u8>, ClientError> {
    let gzipped = response
        .headers()
        .get(CONTENT_ENCODING)
        .is_some_and(|encoding| encoding.as_bytes().eq_ignore_ascii_case(b"gzip"));
    unzipped(&response.bytes()?, gzipped)
}

fn unzipped(body: &[u8], gzipped: bool) -> Result<Vec<u8>, ClientError> {
    if !gzipped {
        return Ok(body.to_vec());
    }
    let mut tunes = Vec::new();
    flate2::read::GzDecoder::new(body)
        .read_to_end(&mut tunes)
        .map_err(|error| ClientError::UnknownError(format!("Can't unzip the tunes: {error}")))?;
    Ok(tunes)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn given_gzipped_tunes_when_reading_them_then_they_are_the_database_itself() {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(b"SQLite format 3\0").unwrap();
        let gzipped = encoder.finish().unwrap();

        let tunes = unzipped(&gzipped, true).unwrap();

        assert_eq!(tunes, b"SQLite format 3\0");
    }

    #[test]
    fn given_tunes_that_were_not_gzipped_when_reading_them_then_they_are_kept_as_they_came() {
        let tunes = unzipped(b"SQLite format 3\0", false).unwrap();

        assert_eq!(tunes, b"SQLite format 3\0");
    }
}
