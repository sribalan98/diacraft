//! The units of one kind a decode has read, in a table where no unit is an allocation of its own.

use std::collections::HashMap;

use super::{Made, Slot};

/// How many different units one key holds. A unit past it is not entered, and a unit equal to it is decoded as it is.
pub const BUCKET_MAX: usize = 4;

/// The end of a list of units.
const NO_UNIT: u32 = u32::MAX;

/// The most bytes of one chunk of streams, unless a stream is longer: a table that holds a few units holds a few kilobytes (its first chunk is as long as its first stream), and a
/// table of millions of them holds chunks that are each one allocation of their own, so that no unit is a small allocation between the model's.
pub(super) const LAST_CHUNK_BYTES: usize = 1 << 20;

/// The units of one kind a decode has read: **no unit is an allocation of its own** (a box and a `Vec` for each unit would spread the model
/// beside the table between small allocations, which a walk of the model, and every edit after the read, would pay for). The head of the list of the units under a key is in a map, the units
/// are in one array that grows by doubling, each with the place of the next unit under its key, and the streams are in chunks that are large allocations (up to
/// [`LAST_CHUNK_BYTES`]). Each key holds the different units that have it, at most [`BUCKET_MAX`].
pub(in crate::model) struct Table<T> {
    heads: HashMap<u128, u32>,
    slots: Vec<Slot<T>>,
    chunks: Vec<Vec<u8>>,
}

impl<T> Table<T> {
    pub(super) fn new() -> Table<T> {
        Table { heads: HashMap::new(), slots: Vec::new(), chunks: Vec::new() }
    }

    /// The bytes of the stream a slot holds.
    fn stream_of(&self, slot: &Slot<T>) -> Option<&[u8]> {
        stream_in(&self.chunks, slot.chunk, slot.start, slot.len)
    }

    /// The units under `key`, the latest entered first. A list is at most [`BUCKET_MAX`] long, and the walk never follows more.
    fn under(&self, key: u128) -> impl Iterator<Item = &Slot<T>> {
        let mut at = self.heads.get(&key).copied().unwrap_or(NO_UNIT);
        let mut left = BUCKET_MAX;
        std::iter::from_fn(move || {
            left = left.checked_sub(1)?;
            let slot = self.slots.get(usize::try_from(at).ok()?)?;
            at = slot.next;
            Some(slot)
        })
    }

    /// The entry of the key whose stream is one `same` says yes to.
    pub(super) fn find(&self, key: u128, same: impl Fn(&[u8]) -> bool) -> Option<&Slot<T>> {
        self.under(key).find(|slot| self.stream_of(slot).is_some_and(&same))
    }

    /// Whether the key can hold another unit.
    pub(super) fn has_room(&self, key: u128) -> bool {
        self.under(key).count() < BUCKET_MAX && u32::try_from(self.slots.len()).is_ok_and(|n| n < NO_UNIT)
    }

    /// The length of the chunk that a stream of `len` bytes needs made for it, or `None` when it fits at the end of the last one: the first chunk is as long as the stream, each next
    /// is twice as long as the last (to [`LAST_CHUNK_BYTES`]) and never shorter than the stream.
    fn new_chunk_for(&self, len: usize) -> Option<usize> {
        chunk_for(self.chunks.last().map(|last| (last.capacity(), last.len())), len)
    }

    /// What a stream of `len` bytes makes beyond itself, in bytes: the room of the chunk made for it, less the stream, and nothing when it fits in the last chunk.
    pub(super) fn chunk_slack(&self, len: usize) -> usize {
        self.new_chunk_for(len).map_or(0, |size| size.saturating_sub(len))
    }

    /// Makes the room for a stream of `len` bytes at the end of the last chunk, in a new chunk if it does not fit there. `None` when the chunk cannot be had.
    fn room_for(&mut self, len: usize) -> Option<()> {
        if let Some(size) = self.new_chunk_for(len) {
            let mut chunk: Vec<u8> = Vec::new();
            chunk.try_reserve_exact(size).ok()?;
            self.chunks.push(chunk);
        }
        Some(())
    }

    /// Enters a unit under its key, if the key has room for another, **its stream of `len` bytes made by `fill` at the end of a chunk**: the stream is no allocation of its own, not even
    /// for the moment it is made in (a box made and let go for each unit would be a hole in the memory the model is being built in). `false`, and nothing entered, when the key has no room, the
    /// room for the stream cannot be had, or `fill` did not make `len` bytes.
    pub(in crate::model) fn put_with(&mut self, key: u128, len: usize, made: Made<T>, fill: impl FnOnce(&mut Vec<u8>)) -> bool {
        if !self.has_room(key) {
            return false;
        }
        let (Ok(stream_len), Ok(at)) = (u32::try_from(len), u32::try_from(self.slots.len())) else { return false };
        if self.room_for(len).is_none() {
            return false;
        }
        let Ok(chunk_at) = u32::try_from(self.chunks.len().saturating_sub(1)) else { return false };
        let Some(chunk) = self.chunks.last_mut() else { return false };
        let Ok(start) = u32::try_from(chunk.len()) else { return false };
        fill(chunk);
        if chunk.len() != usize::try_from(start).unwrap_or(usize::MAX).saturating_add(len) {
            chunk.truncate(usize::try_from(start).unwrap_or(0));
            return false;
        }
        let next = self.heads.insert(key, at).unwrap_or(NO_UNIT);
        self.slots.push(Slot { items: made.items, unknown: made.unknown, value: made.value, next, chunk: chunk_at, start, len: stream_len });
        true
    }
}

/// The bytes `len` from `start` of the chunk `chunk` of `chunks`, or `None` when the chunk is not there or does not hold them all ([`Table::stream_of`]).
fn stream_in(chunks: &[Vec<u8>], chunk: u32, start: u32, len: u32) -> Option<&[u8]> {
    let start = usize::try_from(start).ok()?;
    let end = start.checked_add(usize::try_from(len).ok()?)?;
    chunks.get(usize::try_from(chunk).ok()?)?.get(start..end)
}

/// [`Table::new_chunk_for`] of a table whose last chunk has this `(capacity, length)`, or none.
fn chunk_for(last: Option<(usize, usize)>, len: usize) -> Option<usize> {
    match last {
        Some((capacity, used)) if capacity.saturating_sub(used) >= len => None,
        Some((capacity, _)) => Some(capacity.saturating_mul(2).min(LAST_CHUNK_BYTES).max(len)),
        None => Some(len),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/share/table/fixtures.rs"]
mod fixtures;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/share/table/probes.rs"]
mod probes;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/sheetxml/src/model/share/table/kani_proofs.rs"]
mod kani_proofs;
