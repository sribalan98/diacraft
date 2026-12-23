//! A stream compared with one kept: it is the same if every byte is, and nothing more is said or left.

use super::Sink;

/// A stream compared with one kept: it is the same if every byte is, and nothing more is said or left.
pub(super) struct Comparing<'c> {
    pub(super) rest: &'c [u8],
    pub(super) same: bool,
}

impl Sink for Comparing<'_> {
    fn put(&mut self, bytes: &[u8]) {
        match self.rest.strip_prefix(bytes) {
            Some(rest) if self.same => self.rest = rest,
            _ => self.same = false,
        }
    }

    fn done(&self) -> bool {
        !self.same
    }
}
