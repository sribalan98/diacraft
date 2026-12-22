//! The key of a stream, and its length.

use std::hash::{DefaultHasher, Hasher};

use super::Sink;

/// The key of a stream, and its length.
pub(super) struct Hashing {
    pub(super) a: DefaultHasher,
    pub(super) b: DefaultHasher,
    pub(super) len: u64,
    pub(super) relative: bool,
}

impl Sink for Hashing {
    fn put(&mut self, bytes: &[u8]) {
        self.a.write(bytes);
        self.b.write(bytes);
        self.len = self.len.saturating_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    }

    fn relative(&mut self) {
        self.relative = true;
    }
}
