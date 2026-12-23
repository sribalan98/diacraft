//! The bytes of an asset: the program's own (a `static`, not copied) or what a host fetched (shared, so that asking again copies nothing).

use std::sync::Arc;

/// The bytes of an asset: the program's own (a `static`, not copied) or what a host fetched (shared, so that asking again copies nothing).
#[derive(Clone, Debug)]
pub enum Bytes {
    Static(&'static [u8]),
    Shared(Arc<[u8]>),
}

impl Bytes {
    /// The bytes.
    pub fn as_slice(&self) -> &[u8] {
        match self {
            Bytes::Static(bytes) => bytes,
            Bytes::Shared(bytes) => bytes,
        }
    }
}

impl PartialEq for Bytes {
    fn eq(&self, other: &Bytes) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for Bytes {}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/host/asset_host/bytes/tests.rs"]
mod tests;
