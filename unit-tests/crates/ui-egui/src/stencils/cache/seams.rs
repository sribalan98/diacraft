//! What a cache holds, as the tests read it, behind the `test-support` feature: whether a key is held, without counting it as looked at.

use super::Kept;

impl<V, const ENTRIES: usize, const BYTES: usize> Kept<V, ENTRIES, BYTES> {
    /// The value of `key`, if it is held, without counting it as looked at.
    pub fn peek(&self, key: &str) -> Option<&V> {
        self.held.get(key).map(|slot| &slot.value)
    }
}
