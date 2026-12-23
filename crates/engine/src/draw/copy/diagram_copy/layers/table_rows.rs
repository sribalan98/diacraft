//! The row numbers of a page's layer table.

use std::collections::HashSet;

/// The row numbers of a page's layer table.
pub(super) struct TableRows {
    numbers: HashSet<u32>,
}

impl TableRows {
    pub(super) fn new(numbers: impl Iterator<Item = u32>) -> TableRows {
        TableRows { numbers: numbers.collect() }
    }

    /// Whether no row of the table is among those `list` names: one lookup for each, however many rows the table has.
    pub(super) fn names_none(&self, list: &[u32]) -> bool {
        !list.iter().any(|ix| {
            crate::tally::draw::row_looked_at(1);
            self.numbers.contains(ix)
        })
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/layers/table_rows/tests.rs"]
mod tests;
