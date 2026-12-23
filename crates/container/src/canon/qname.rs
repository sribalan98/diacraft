//! An expanded name: borrowed from the parsed tree.

use super::Name;

/// An expanded name: borrowed from the parsed tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct QName<'a> {
    pub(super) ns: &'a str,
    pub(super) local: &'a str,
}

impl QName<'_> {
    pub(super) fn is(&self, n: &Name) -> bool {
        self.ns == n.ns && self.local == n.local
    }
}
