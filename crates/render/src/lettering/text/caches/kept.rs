//! A table of things made for a frame and kept for the next, within a budget of bytes.

use std::collections::HashMap;
use std::hash::Hash;

/// What a table holds, by key, with the bytes each takes and the frame it was last asked for.
///
/// **The table is never emptied for being full.** A walk goes in the order of the page, so a table that starts again when it is full holds the end of the page when the next frame asks for its
/// beginning, and nothing it holds is ever used. When there is no room, what neither this frame nor the one before asked for is let go (the shapes of another page, or of a part of the page that is
/// out of view), and if that makes no room the new thing is not kept: the frame that made it uses it, and the next makes it again.
#[derive(Debug)]
pub(crate) struct Kept<K, V> {
    held: HashMap<K, Entry<V>>,
    /// The bytes of what is held, and the most there may be.
    bytes: usize,
    most: usize,
    /// The frame being drawn, and the one in which room was last made.
    frame: u64,
    swept: u64,
}

#[derive(Debug)]
struct Entry<V> {
    value: V,
    bytes: usize,
    frame: u64,
}

impl<K: Eq + Hash, V: Clone> Kept<K, V> {
    /// An empty table of at most `most` bytes.
    pub(crate) fn within(most: usize) -> Kept<K, V> {
        Kept { held: HashMap::new(), bytes: 0, most, frame: 1, swept: 0 }
    }

    /// Another frame begins.
    pub(crate) fn begin_frame(&mut self) {
        self.frame = self.frame.saturating_add(1);
    }

    /// What is kept under `key`, asked for by this frame.
    pub(crate) fn get(&mut self, key: &K) -> Option<V> {
        let entry = self.held.get_mut(key)?;
        entry.frame = self.frame;
        Some(entry.value.clone())
    }

    /// Keeps `value`, of `bytes` beside its place in the table, if there is room for it.
    pub(crate) fn keep(&mut self, key: K, value: V, bytes: usize) {
        let bytes = bytes.saturating_add(size_of::<(K, Entry<V>)>());
        if !self.has_room(bytes) && self.swept != self.frame {
            self.swept = self.frame;
            let recent = self.frame.saturating_sub(1);
            self.held.retain(|_, entry| entry.frame >= recent);
            self.bytes = self.held.values().fold(0, |sum, entry| sum.saturating_add(entry.bytes));
        }
        if self.has_room(bytes) {
            let before = self.held.insert(key, Entry { value, bytes, frame: self.frame }).map_or(0, |entry| entry.bytes);
            self.bytes = self.bytes.saturating_sub(before).saturating_add(bytes);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.held.clear();
        self.bytes = 0;
    }

    fn has_room(&self, bytes: usize) -> bool {
        self.bytes.saturating_add(bytes) <= self.most
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/lettering/text/caches/kept/tests.rs"]
mod tests;
