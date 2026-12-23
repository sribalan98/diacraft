//! The source of the bytes a decode asks for, by the number of the blob.

use diacraft_sheetxml::model::{BlobId, BlobSource};
use std::collections::HashMap;
use std::sync::Arc;

/// The source of the bytes a decode asks for, by the number of the blob.
pub(super) struct Blobs(pub(super) HashMap<u32, Arc<[u8]>>);

impl BlobSource for Blobs {
    fn get(&self, id: BlobId) -> Option<Arc<[u8]>> {
        self.0.get(&id.0).cloned()
    }
}
