//! The pane's list from an answer of `data.conflicts`, and the line that says what it leaves out.

use serde_json::Value;

use super::{Listed, count_of};

/// The most conflicts the pane lists, and the most rows Select Matching Row lists.
const MOST_LISTED: usize = 4_096;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Answer {
    pub(super) listed: Vec<Listed>,
    /// How many shapes in conflict the answer left out.
    pub(super) left_out: usize,
    /// How many shapes are in conflict in all.
    pub(super) conflict_count: usize,
    /// The line under the introduction when the answer leaves some conflicts out.
    pub(super) line: Option<String>,
}

impl Answer {
    /// Turns an answer of `data.conflicts` into the pane's list and its line.
    pub(super) fn of(answer: &Value) -> Answer {
        let listed: Vec<Listed> = answer
            .get("conflicts")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Listed::of).take(MOST_LISTED).collect())
            .unwrap_or_default();
        let left_out = count_of(answer.get("left_out"));
        let conflict_count = answer
            .get("conflict_count")
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or_else(|| listed.len().saturating_add(left_out));
        let line = (left_out > 0).then(|| format!("Listed: {} of {conflict_count}. Resolve these, and the rest are listed.", listed.len()));
        Answer { listed, left_out, conflict_count, line }
    }
}
