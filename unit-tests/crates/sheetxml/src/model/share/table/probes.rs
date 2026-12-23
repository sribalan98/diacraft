//! Readers for the share table's tests.

use super::Table;

impl<T> Table<T> {
    pub(in crate::model) fn len(&self) -> usize {
        self.slots.len()
    }

    /// How many chunks the streams are in.
    pub(in crate::model::share) fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// The bytes the chunks have room for, and the bytes of streams they hold.
    pub(in crate::model::share) fn chunk_bytes(&self) -> (usize, usize) {
        (self.chunks.iter().map(Vec::capacity).sum(), self.chunks.iter().map(Vec::len).sum())
    }

    /// How many entries hold the copy of their unit.
    pub(in crate::model) fn values_kept(&self) -> usize {
        self.slots.iter().filter(|e| e.value.is_some()).count()
    }
}
