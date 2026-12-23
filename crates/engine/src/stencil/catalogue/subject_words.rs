//! The subject words of the built-in stencils (to -6): the words a person types for the kind of shape a stencil holds. Every shape of a
//! stencil is searched by its stencil's words as by its own, so `plumbing` finds the shapes of Plumbing, whose names do not hold the word. The name of a stencil is not searched, and a
//! stencil file a person opens has no words here. They are read by the search alone: no drawing and no stencil file is written with them.
//!
//! The words are in `subject_words.tsv`, one stencil to a line, and nowhere else: not in the master tables and not in the stencil index.

use std::collections::HashMap;
use std::sync::LazyLock;

/// The table: a stencil's id, a tab and its words with commas between them; a line that begins with `#` says what the table is.
const TABLE: &str = include_str!("../subject_words.tsv");

/// The lines of the table, in its order: each stencil's id and its words.
fn rows() -> impl Iterator<Item = (&'static str, &'static str)> {
    TABLE.lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.split_once('\t'))
}

/// The words of the stencil `stencil` (a built-in stencil's id, or a bundled one's); none for a stencil the table does not have.
pub(in crate::stencil) fn of(stencil: &str) -> &'static str {
    static WORDS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| rows().collect());
    WORDS.get(stencil).copied().unwrap_or("")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/catalogue/subject_words/tests.rs"]
mod tests;
