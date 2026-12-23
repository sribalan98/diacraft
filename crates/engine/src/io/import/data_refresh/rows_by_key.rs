//! The rows of a data set that have each key, worked out once for a list of many shapes in conflict: the key of a row is read once, whatever the number of the conflicts, of which a file may hold many thousands.

use diacraft_doc::data_sets::{DataSet, KeyValue};
use std::collections::HashMap;

/// The rows of a data set that have each key, worked out once for a list of many shapes in conflict: the key of a row is read once, whatever the number of the conflicts, of which a file may
/// hold many thousands.
#[derive(Debug, Default)]
pub(crate) struct RowsByKey {
    /// Where each row's group is in `groups`, by the row's id.
    group_of: HashMap<u32, usize>,
    groups: Vec<Vec<u32>>,
}

impl RowsByKey {
    /// The rows of `set` by their keys; nothing for a set keyed by row order, whose rows are told apart by their place.
    pub(crate) fn of(set: &DataSet) -> RowsByKey {
        let mut made = RowsByKey::default();
        let mut places: HashMap<Vec<KeyValue>, usize> = HashMap::new();
        for row in set.rows().iter() {
            let Some(key) = set.key_values(&row.values) else { return RowsByKey::default() };
            let at = *places.entry(key).or_insert(made.groups.len());
            match made.groups.get_mut(at) {
                Some(group) => group.push(row.id),
                None => made.groups.push(vec![row.id]),
            }
            made.group_of.insert(row.id, at);
        }
        made
    }

    /// The rows with the key of row `row`, which [`same_key`](super::same_key) gives for one row: none when the set has no such row.
    pub(crate) fn like(&self, row: u32) -> &[u32] {
        self.group_of.get(&row).and_then(|at| self.groups.get(*at)).map_or(&[], Vec::as_slice)
    }
}
