//! The blobs that have one size and one stamp, at most [`BUCKET_MAX`] of them: what a table compares a new byte string with, and nothing else.

use crate::model::share::BUCKET_MAX;

/// The blobs that have one size and one stamp, at most [`BUCKET_MAX`] of them: what a table compares a new byte string with, and nothing else.
///
/// The stamp is no secret and no proof (FNV over 64 bits, and a file can state any stamp), so a file can hold any number of different byte strings of one size that
/// have one stamp. A bucket that held them all would make each new one cost a comparison with every earlier one. A bucket holds the first [`BUCKET_MAX`], and **a
/// byte string past a full bucket is compared with those and, when none is equal to it, is a blob of its own and is not entered**: it is never joined to another by the
/// stamp, and a later copy of it is another blob (an honest model never has more than a few byte strings with one stamp, so nothing it holds is stored twice).
#[derive(Debug, Default)]
pub struct StampBucket(Vec<u32>);

impl StampBucket {
    /// The first blob of the bucket that `same` says yes to. **`same` is asked at most [`BUCKET_MAX`] times**, whatever the bucket holds.
    pub fn find(&self, mut same: impl FnMut(u32) -> bool) -> Option<u32> {
        self.0.iter().take(BUCKET_MAX).copied().find(|id| same(*id))
    }

    /// Enters blob `id`, if the bucket has room for it: `false` when it is full and `id` is not entered.
    pub fn add(&mut self, id: u32) -> bool {
        let room = self.0.len() < BUCKET_MAX;
        if room {
            self.0.push(id);
        }
        room
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/blobs/stamp_bucket/tests.rs"]
mod tests;
