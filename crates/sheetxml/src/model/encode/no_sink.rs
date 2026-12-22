//! A sink for the second pass of an encode: every blob is known already, and one that is not is a bug of the encoder, refused in words.

use std::sync::Arc;

use super::super::{BlobId, BlobSink, CodecError};

/// A sink for the second pass of an encode: every blob is known already, and one that is not is a bug of the encoder, refused in words.
pub(crate) struct NoSink;

impl BlobSink for NoSink {
    fn put(&mut self, _bytes: &Arc<[u8]>, _media_type: &str) -> Result<BlobId, CodecError> {
        Err(CodecError::malformed("document", "a byte string that the first pass of the save did not meet"))
    }
}
