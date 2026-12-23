//! What tests do to the blobs a [`MemBlobs`] holds and the program does not: lose one, and put other bytes in its place.

use std::sync::Arc;

use crate::model::{BlobId, MemBlobs};

impl MemBlobs {
    /// Loses blob `id`, as a damaged package would: [`BlobSource::get`](crate::model::BlobSource::get) then gives `None`. For the tests of a lost blob.
    pub fn lose(&mut self, id: BlobId) {
        self.lost.insert(id.0);
    }

    /// Puts other bytes in the place of blob `id`'s, which a source that lies would give. For the tests of a record that disagrees with its entry.
    pub fn replace(&mut self, id: BlobId, bytes: Arc<[u8]>) {
        if let Some(slot) = usize::try_from(id.0).ok().and_then(|at| self.blobs.get_mut(at)) {
            slot.0 = bytes;
            // What was found by pointer or by stamp is not what is held any more.
            self.by_stamp.clear();
            self.by_pointer.clear();
        }
    }
}
