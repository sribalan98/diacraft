//! A relationships part as a map from `Id` to the row, the first row winning (as `Rels::get` does, and as the package's own warning says).

use std::collections::HashMap;

use diacraft_opc::{Rel, Rels};

/// A relationships part as a map from `Id` to the row, the first row winning (as `Rels::get` does, and as the package's own warning says). The rows are kept
/// in the order of the file as well, whole, for the reader that holds the ones no field of the model says (`held.rs`).
pub(crate) struct RelMap {
    rows: Vec<Rel>,
    /// `Id` to the place of the first row that has it.
    by_id: HashMap<String, usize>,
}

impl RelMap {
    pub(crate) fn new(rels: Rels) -> RelMap {
        let mut by_id = HashMap::with_capacity(rels.items.len());
        for (at, rel) in rels.items.iter().enumerate() {
            by_id.entry(rel.id.clone()).or_insert(at);
        }
        RelMap { rows: rels.items, by_id }
    }

    pub(crate) fn get(&self, id: &str) -> Option<&Rel> {
        self.by_id.get(id).and_then(|&at| self.rows.get(at))
    }

    /// Every row, in the order of the file.
    pub(crate) fn rows(&self) -> &[Rel] {
        &self.rows
    }
}
