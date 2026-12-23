//! Fixtures for the share table's tests.

use super::super::Made;
use super::super::fixtures::Entry;
use super::Table;

impl<T> Table<T> {
    /// [`Table::put_with`] with the stream given as a box.
    pub(in crate::model::share) fn put(&mut self, key: u128, entry: Entry<T>) -> bool {
        let made = Made { items: entry.items, unknown: entry.unknown, value: entry.value };
        self.put_with(key, entry.stream.len(), made, |chunk| chunk.extend_from_slice(&entry.stream))
    }
}
