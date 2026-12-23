//! The rows of a kind that a text names, in the order their formats first came: row 0 is the cell's own.

use std::collections::HashMap;
use std::hash::Hash;

/// The most rows of `Character` or `Paragraph` that a text names: the numbers 0 to 65,535, all a reader takes.
const MAX_ROWS: usize = 65_536;

/// The rows of a kind that a text names, in the order their formats first came: row 0 is the cell's own.
pub(super) struct Rows<K> {
    index: HashMap<K, u32>,
    pub(super) list: Vec<K>,
}

impl<K: Clone + Eq + Hash> Rows<K> {
    pub(super) fn new(base: K) -> Rows<K> {
        let mut index = HashMap::new();
        index.insert(base.clone(), 0);
        Rows { index, list: vec![base] }
    }

    /// The row of `key`: made when there is none and there is room for it; `None` when there is neither.
    pub(super) fn row(&mut self, key: K) -> Option<u32> {
        if let Some(row) = self.index.get(&key) {
            return Some(*row);
        }
        if self.list.len() >= MAX_ROWS {
            return None;
        }
        let row = u32::try_from(self.list.len()).ok()?;
        self.index.insert(key.clone(), row);
        self.list.push(key);
        Some(row)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/contents/text/rows/tests.rs"]
mod tests;
