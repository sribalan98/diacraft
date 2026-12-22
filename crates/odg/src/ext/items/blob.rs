//! A byte string that rides in an entry of its own.

use std::sync::Arc;

/// A byte string that rides in an entry of its own.
#[derive(Clone)]
pub(crate) struct Blob {
    /// The entry's name, `DiaCraft/blob<n>.<ext>`.
    pub name: String,
    pub media_type: String,
    pub bytes: Arc<[u8]>,
}

impl std::fmt::Debug for Blob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Blob({}, {} bytes)", self.name, self.bytes.len())
    }
}
