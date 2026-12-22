//! A 128-bit digest: two SipHash states started differently, fed the same.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// A 128-bit digest: two SipHash states started differently, fed the same.
pub(super) struct Digest(DefaultHasher, DefaultHasher);

impl Digest {
    pub(super) fn new() -> Digest {
        let (mut a, mut b) = (DefaultHasher::new(), DefaultHasher::new());
        0x5A_u8.hash(&mut a);
        0xA5_u8.hash(&mut b);
        Digest(a, b)
    }

    pub(super) fn put<T: Hash + ?Sized>(&mut self, value: &T) {
        value.hash(&mut self.0);
        value.hash(&mut self.1);
    }

    pub(super) fn finish(&self) -> u128 {
        (u128::from(self.0.finish()) << 64) | u128::from(self.1.finish())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/compare/diff/digest/tests.rs"]
mod tests;
