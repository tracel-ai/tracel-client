use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_with::{DeserializeFromStr, SerializeDisplay};

/// What to ask of a cluster's log: the lines of a time range, newest first, a page at a time.
#[derive(Clone, Debug)]
pub struct MetabolicLogQuery {
    /// The start of the range, as RFC 3339. The range includes it.
    pub from: String,
    /// The end of the range, as RFC 3339. The range includes it.
    pub to: String,
    /// The most lines the page holds.
    pub limit: u32,
    /// How many lines come before the page, newest first.
    pub offset: u32,
    /// Only the lines of the node with this name.
    pub node: Option<String>,
    /// Only the lines of the program with this name.
    pub program: Option<String>,
}

/// The label a line carries the name of its node under.
const NODE_LABEL: &str = "node";

/// The label a line carries the name of its program under, or the id of its instance once
/// the program is gone.
const PROGRAM_LABEL: &str = "instance";

#[derive(Serialize)]
pub(super) struct LogQueryRequest<'a> {
    from: &'a str,
    to: &'a str,
    limit: u32,
    offset: u32,
    metadata_filters: Vec<MetadataFilter<'a>>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MetadataFilter<'a> {
    Equals { key: &'static str, value: &'a str },
}

impl MetabolicLogQuery {
    pub(super) fn request(&self) -> LogQueryRequest<'_> {
        let labelled = [(NODE_LABEL, &self.node), (PROGRAM_LABEL, &self.program)];
        LogQueryRequest {
            from: &self.from,
            to: &self.to,
            limit: self.limit,
            offset: self.offset,
            metadata_filters: labelled
                .into_iter()
                .filter_map(|(key, value)| {
                    Some(MetadataFilter::Equals {
                        key,
                        value: value.as_deref()?,
                    })
                })
                .collect(),
        }
    }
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

    /// The name of the program the line is about, or the id of its instance once the program
    /// is gone.
    pub fn program(&self) -> Option<&str> {
        self.metadata.get(PROGRAM_LABEL)?.as_str()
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
    use serde_json::json;

    use super::*;

    fn query(node: Option<&str>, program: Option<&str>) -> MetabolicLogQuery {
        MetabolicLogQuery {
            from: "2026-12-10T10:00:00Z".into(),
            to: "2026-12-10T11:00:00Z".into(),
            limit: 100,
            offset: 0,
            node: node.map(String::from),
            program: program.map(String::from),
        }
    }

    #[test]
    fn given_a_node_and_a_program_when_asking_for_lines_then_each_is_an_equality_on_its_label() {
        let query = query(Some("gpu-2"), Some("support"));

        let body = serde_json::to_value(query.request()).unwrap();

        assert_eq!(
            body["metadata_filters"],
            json!([
                { "type": "equals", "key": "node", "value": "gpu-2" },
                { "type": "equals", "key": "instance", "value": "support" },
            ])
        );
    }
}
