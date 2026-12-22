//! A sink for a fragment that holds no bytes: a shell never holds a picture or a part.

use diacraft_sheetxml::model::{BlobId, CodecError};
use std::sync::Arc;

/// A sink for a fragment that holds no bytes: a shell never holds a picture or a part.
pub(super) struct NoSink;

impl diacraft_sheetxml::model::BlobSink for NoSink {
    fn put(&mut self, _: &Arc<[u8]>, _: &str) -> Result<BlobId, CodecError> {
        Err(CodecError::Malformed { part: "item".to_owned(), why: "a fragment that holds bytes" })
    }
}
