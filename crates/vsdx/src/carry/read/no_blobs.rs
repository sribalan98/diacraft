//! The byte source of an item that holds none.

use std::sync::Arc;

use diacraft_sheetxml::model::{BlobId, BlobSource};

/// A source with no bytes: the items of a page, master, style or shape hold none.
pub(super) struct NoBlobs;

impl BlobSource for NoBlobs {
    fn get(&self, _: BlobId) -> Option<Arc<[u8]>> {
        None
    }
}
