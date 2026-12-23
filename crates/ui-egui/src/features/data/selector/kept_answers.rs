//! What the file of the Data Selector said for each way it was read, kept while the file stays as it was: a choice made again reads nothing.

use std::path::Path;
use std::sync::Arc;

use diacraft_engine::file::FileStamp;
use serde_json::Value;

use crate::features::data::file::Preview;

/// The most values the answers kept may hold together. The newest answer is kept whatever it holds.
const MOST_VALUES: usize = 400_000;

/// One answer.
struct Kept {
    /// What `data.preview` was asked.
    params: Value,
    answer: Arc<Preview>,
    /// The file when it was read.
    stamp: FileStamp,
}

/// The answers, the newest last.
#[derive(Default)]
pub(super) struct KeptAnswers {
    kept: Vec<Kept>,
}

impl KeptAnswers {
    /// What the file at `path` said to `params`, if it was read so and has not changed since. When the file has changed, nothing kept of it stands.
    pub(super) fn of(&mut self, params: &Value, path: &str) -> Option<Arc<Preview>> {
        let kept = self.kept.iter().find(|kept| kept.params == *params)?;
        if kept.stamp.still_fits(Path::new(path)) {
            return Some(Arc::clone(&kept.answer));
        }
        self.kept.clear();
        None
    }

    pub(super) fn keep(&mut self, params: Value, answer: &Arc<Preview>, stamp: FileStamp) {
        // An answer of the file as it was before is of no use beside one of the file as it is.
        self.kept.retain(|kept| kept.params != params && kept.stamp == stamp);
        self.kept.push(Kept { params, answer: Arc::clone(answer), stamp });
        let held: Vec<usize> = self.kept.iter().map(|kept| values_of(&kept.answer)).collect();
        self.kept.drain(..too_many(&held, MOST_VALUES));
    }

    pub(super) fn clear(&mut self) {
        self.kept.clear();
    }
}

/// How many values an answer holds; one at least, so that empty answers are not kept without end.
fn values_of(answer: &Preview) -> usize {
    answer.rows.iter().map(Vec::len).fold(answer.headings.len().max(1), usize::saturating_add)
}

/// How many of the oldest answers go, so that what the others hold together (`held`, the oldest first) is `most` or less. The newest never goes.
fn too_many(held: &[usize], most: usize) -> usize {
    let mut together = 0_usize;
    let mut stay = 0_usize;
    for values in held.iter().rev() {
        together = together.saturating_add(*values);
        if stay > 0 && together > most {
            break;
        }
        stay += 1;
    }
    held.len().saturating_sub(stay)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/data/selector/kept_answers/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/features/data/selector/kept_answers/kani_proofs.rs"]
mod kani_proofs;
