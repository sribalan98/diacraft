//! A sink and source for a sheet, which holds no picture.

use diacraft_sheetxml::model::{BlobId, BlobSink, BlobSource, CodecError};
use std::sync::Arc;

/// A sink and source for a sheet, which holds no picture.
pub(crate) struct NoBlobs;

impl BlobSink for NoBlobs {
    fn put(&mut self, _bytes: &Arc<[u8]>, _media_type: &str) -> Result<BlobId, CodecError> {
        Err(CodecError::Malformed { part: "sheet".to_owned(), why: "a sheet holds no picture" })
    }
}

impl BlobSource for NoBlobs {
    fn get(&self, _id: BlobId) -> Option<Arc<[u8]>> {
        None
    }
}
