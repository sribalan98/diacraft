//! A sink that numbers each byte string by its allocation, and keeps and reads none of it.

use std::collections::HashMap;
use std::sync::Arc;

use super::super::{BlobId, BlobSink, CodecError};

/// A sink that numbers each byte string by its allocation, and keeps and reads none of it.
#[derive(Default)]
pub(super) struct Numbered(HashMap<(usize, usize), u32>);

impl BlobSink for Numbered {
    fn put(&mut self, bytes: &Arc<[u8]>, _media_type: &str) -> Result<BlobId, CodecError> {
        let next = u32::try_from(self.0.len()).unwrap_or(u32::MAX);
        Ok(BlobId(*self.0.entry((Arc::as_ptr(bytes).cast::<u8>().addr(), bytes.len())).or_insert(next)))
    }
}
