//! A paragraph of the model: its characters, its paragraph row's style (`None` when the row has no cell) and its runs (empty when it has no run that is styled).

use crate::write::paragraphs::runs::Props;
use crate::write::paragraphs::runs::Run;
use crate::write::paragraphs::runs::key_of;
use std::sync::Arc;

/// A paragraph of the model: its characters, its paragraph row's style (`None` when the row has no cell) and its runs (empty when it has no run that is
/// styled).
#[derive(Clone, Debug, Default)]
pub(crate) struct View {
    pub chars: String,
    pub pp: Option<Arc<Props>>,
    pub runs: Vec<Run>,
    /// For a paragraph with no character: the `Character` row in force at its end (a marker in it, or the last one before it), which a file cannot hold (the reader
    /// makes no run of no character). Not part of what two paragraphs are the same by: it is what a save that would lose it asks about.
    pub empty: Option<Arc<Props>>,
    /// The fields the model holds in the paragraph (a `fld` that lies wholly in it), in order: where the splice writer writes again the element of a field whose
    /// characters a refresh changed. Not part of what two paragraphs are the same by: their characters are.
    pub fields: Vec<super::super::zero::FieldAt>,
}

impl View {
    /// Whether two paragraphs are the same to a save: the characters, the cells of the paragraph's row and each run's row.
    pub(crate) fn same(&self, other: &View) -> bool {
        self.pp_same(other) && self.chars == other.chars && self.runs_same(other)
    }

    pub(crate) fn pp_same(&self, other: &View) -> bool {
        key_of(&self.pp) == key_of(&other.pp)
    }

    /// The runs, by their ends and the cells of their rows, the same in both.
    pub(crate) fn runs_same(&self, other: &View) -> bool {
        self.runs.len() == other.runs.len()
            && self.runs.iter().zip(&other.runs).all(|(a, b)| (a.start, a.end) == (b.start, b.end) && key_of(&a.props) == key_of(&b.props))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/view/tests.rs"]
mod tests;
