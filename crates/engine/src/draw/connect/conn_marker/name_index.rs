//! The rows of a section that have a name, told by name as a reference in a formula tells them: **the exact spelling first**, and only when no row spells the name so, the first row of that name in any letter case.

use std::collections::HashMap;

/// The rows of a section that have a name, told by name as a reference in a formula tells them: **the exact spelling first**, and only when no row
/// spells the name so, the first row of that name in any letter case. Every reading of a name that a marker's term makes goes through it: the reading of the marker's text
/// ([`parse`](crate::draw::conn_marker::parse)), and a halving's reading of which row each of the marker's terms names (`conn_points`). A look at each of two maps, however many rows share a name.
pub(crate) struct NameIndex {
    exact: HashMap<String, u32>,
    folded: HashMap<String, u32>,
}

impl NameIndex {
    /// `rows` are the named rows in the section's order, each as the number it is told by (its `IX`, or its place in a section keyed by name) and its name. Of rows that spell a
    /// name alike, and of rows that spell it alike but for its case, the first is the one found.
    pub(crate) fn new<'a>(rows: impl IntoIterator<Item = (u32, &'a str)>) -> NameIndex {
        let (mut exact, mut folded) = (HashMap::new(), HashMap::new());
        for (number, name) in rows {
            exact.entry(name.to_owned()).or_insert(number);
            folded.entry(name.to_ascii_lowercase()).or_insert(number);
        }
        NameIndex { exact, folded }
    }

    /// The number of the row `name` names: the row that spells it so, else the first row of the name in any case, else `None`.
    pub(crate) fn find(&self, name: &str) -> Option<u32> {
        self.exact.get(name).or_else(|| self.folded.get(&name.to_ascii_lowercase())).copied()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/conn_marker/name_index/tests.rs"]
mod tests;
