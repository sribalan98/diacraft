//! A phase of a quick import as the progress box shows it: its outcome and its words.

use super::Outcome;

#[derive(Clone, Debug, Default)]
pub(super) struct Phase {
    pub(super) outcome: Outcome,
    pub(super) words: String,
}

impl Phase {
    pub(super) fn done(words: impl Into<String>) -> Phase {
        Phase { outcome: Outcome::Done, words: words.into() }
    }

    pub(super) fn skipped(words: impl Into<String>) -> Phase {
        Phase { outcome: Outcome::Skipped, words: words.into() }
    }
}
