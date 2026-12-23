//! The results of the sets, as they are applied.

use std::sync::Arc;

use serde_json::{Map, Value, json};

use crate::data_refresh::Matched;
use crate::draw::data_linking::{Decorated, guarded_note};
use crate::draw::data_refresh as drawn;

use super::not_completed;
use super::read_files::Outcome;

/// The results of the sets, as they are applied.
pub(super) struct Applying {
    /// The page to autolink on, and the `ID` new data graphics are above.
    pub(super) page: Option<u32>,
    pub(super) above: u32,
    pub(super) results: Vec<Map<String, Value>>,
    pub(super) done: Vec<u32>,
}

impl Applying {
    /// Puts what was read of data set `id` into `doc`, all of it or none of it.
    pub(super) fn apply(&mut self, doc: &mut diacraft_doc::Document, id: u32, matched: Matched, said: Vec<String>, time: Option<Arc<str>>) -> bool {
        let rows = matched.rows.len();
        let mut trial = doc.clone();
        let outcome = drawn::apply(&mut trial, id, matched, time).and_then(|done| {
            let Some(page) = self.page else { return Ok((done, None)) };
            let linked = drawn::autolink(&mut trial, id, page, &done.added, self.above)?;
            Ok((done, Some(linked)))
        });
        match outcome {
            Ok((done, linked)) => {
                let mut said = said;
                said.extend(guarded_note(done.left));
                let mut result = completed(&done, said, rows);
                if let Some(drawn::Autolinked { linked, decorated }) = linked {
                    let Decorated { highest, notes, .. } = decorated;
                    self.above = self.above.max(highest);
                    if trial.data_sets.get(id).is_some_and(|set| set.link_rules().is_empty()) {
                        result.insert("needs_rules".to_owned(), json!(true));
                    }
                    result.insert("linked".to_owned(), json!(linked));
                    if !notes.is_empty() {
                        let mut said: Vec<Value> = result.get("notes").and_then(Value::as_array).cloned().unwrap_or_default();
                        said.extend(notes.into_iter().map(Value::String));
                        result.insert("notes".to_owned(), Value::Array(said));
                    }
                }
                *doc = trial;
                self.results.push(result);
                self.done.push(id);
                true
            }
            Err(problem) => {
                self.results.push(not_completed(&Outcome::Failed(problem.message)));
                false
            }
        }
    }
}

/// What the refresh of one data set did, as the answer lists it.
fn completed(done: &drawn::Refreshed, said: Vec<String>, rows: usize) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("status".to_owned(), json!("completed"));
    out.insert("rows".to_owned(), json!(rows));
    out.insert("added".to_owned(), json!(done.added.len()));
    out.insert("removed".to_owned(), json!(done.removed));
    out.insert("shapes".to_owned(), json!(done.updated));
    out.insert("conflicts".to_owned(), json!(done.conflicts));
    if !said.is_empty() {
        out.insert("notes".to_owned(), json!(said));
    }
    out
}
