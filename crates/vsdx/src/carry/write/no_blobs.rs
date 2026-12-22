//! A sink for a fragment that holds no bytes: a shell never holds a picture or a part.

use std::sync::Arc;

use diacraft_sheetxml::model::{BlobId, BlobSink, CodecError};

/// A sink for a fragment that holds no bytes: a shell never holds a picture or a part.
pub(super) struct NoBlobs;

impl BlobSink for NoBlobs {
    fn put(&mut self, _: &Arc<[u8]>, _: &str) -> Result<BlobId, CodecError> {
        Err(CodecError::Malformed { part: "item".to_owned(), why: "a fragment that holds bytes" })
    }
}
