use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;
use serde_with::{DeserializeFromStr, SerializeDisplay};

use crate::console::experiment::request::MetadataFilterRequest;

/// The label a line carries the name of its node under.
const NODE_LABEL: &str = "node";

/// What to ask of a cluster's log: the lines of a time range, newest first, a page at a time.
/// It is the body of the Tracel Console's log query, with the node as a name instead of a
/// label filter.
#[derive(Serialize, Clone, Debug)]
pub struct MetabolicLogQuery {
    /// The start of the range, as RFC 3339. The range includes it.
    pub from: String,
    /// The end of the range, as RFC 3339. The range includes it.
    pub to: String,
    /// The most lines the page holds, at least 1: the Tracel Console answers a page of none
    /// with more lines to come, at the same offset, however often it is asked.
    pub limit: u32,
    /// How many lines come before the page, newest first.
    pub offset: u32,
    /// Only the lines of the node with this name.
    #[serde(rename = "metadata_filters", serialize_with = "serialize_node")]
    pub node: Option<String>,
}

fn serialize_node<S: Serializer>(node: &Option<String>, serializer: S) -> Result<S::Ok, S::Error> {
    node_filters(node.as_deref()).serialize(serializer)
}

fn node_filters(node: Option<&str>) -> Vec<MetadataFilterRequest> {
    node.map(|name| MetadataFilterRequest::Equals {
        key: NODE_LABEL.to_string(),
        value: name.to_string(),
    })
    .into_iter()
    .collect()
}

/// A page of a cluster's log, newest line first.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicLogPageResponse {
    pub items: Vec<MetabolicLogLineResponse>,
    /// Whether older lines match too.
    pub has_more: bool,
    /// The offset of the page of those older lines.
    pub next_cursor: Option<u32>,
}

impl MetabolicLogPageResponse {
    /// A page that holds no line and has none after it.
    pub fn empty() -> Self {
        Self {
            items: Vec::new(),
            has_more: false,
            next_cursor: None,
        }
    }
}

/// A line of a cluster's log: an event of a node or a program, a request that did not finish,
/// or a warning of a node.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetabolicLogLineResponse {
    /// When the line was written, as RFC 3339.
    pub timestamp: String,
    pub log_level: MetabolicLogLevel,
    pub message: String,
    /// What the line is about. Each kind of line carries its own labels, which the client
    /// gives no type.
    pub metadata: Value,
}

impl MetabolicLogLineResponse {
    /// The name of the node the line is about.
    pub fn node(&self) -> Option<&str> {
        self.metadata.get(NODE_LABEL)?.as_str()
    }
}

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    strum::Display,
    strum::EnumString,
    SerializeDisplay,
    DeserializeFromStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum MetabolicLogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    /// A level this client does not know, as the server wrote it.
    #[strum(default)]
    Unknown(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_node_when_filtering_lines_then_they_must_carry_its_name_under_the_node_label() {
        let filters = node_filters(Some("gpu-2"));

        assert!(matches!(
            filters.as_slice(),
            [MetadataFilterRequest::Equals { key, value }] if key == "node" && value == "gpu-2"
        ));
    }

    #[test]
    fn given_no_node_when_filtering_lines_then_none_is_filtered_out() {
        assert!(node_filters(None).is_empty());
    }
}
