//! What a comparison is asked: the question of `drawing.compare`, whose it is, and what the window keeps of it for Compare Again.

use diacraft_engine::file_access::ScopeHandle;
use serde_json::{Value, json};

/// What a comparison is asked: the question of `drawing.compare`, whose it is, and what the window keeps of it for Compare Again.
#[derive(Clone, Debug)]
pub(super) struct Ask {
    pub(super) org: bool,
    pub(super) other: String,
    pub(super) newer: bool,
    /// A path the items are to be written to as CSV (Save Results).
    pub(super) results: Option<String>,
    /// OK of the dialog asked it: Cancel there ends it.
    pub(super) of_dialog: bool,
    /// The pane was closed since it was asked: its answer opens nothing.
    pub(super) closed: bool,
    /// The automation roots in force when it was asked. It starts in a later frame, and reads the other drawing and writes the results under them.
    pub(super) scope: ScopeHandle,
}

impl Ask {
    /// A comparison asked now, by whoever this thread works for: a second one never keeps the roots of the one before.
    pub(super) fn new(org: bool, other: &str, newer: bool, results: Option<String>) -> Ask {
        Ask { org, other: other.to_owned(), newer, results, of_dialog: false, closed: false, scope: ScopeHandle::capture() }
    }

    pub(super) fn params(&self) -> Value {
        let mut params =
            json!({ "other": self.other, "this_is": if self.newer { "newer" } else { "older" }, "scope": if self.org { "org" } else { "drawing" } });
        if let (Some(path), Some(map)) = (&self.results, params.as_object_mut()) {
            map.insert("results".to_owned(), json!(path));
        }
        params
    }
}
