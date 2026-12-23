//! An attribute the save wrote, placed in the part made: the page of the part it is on and the ordinal its element has there, and which attribute it is.

use crate::read::values::names::Ns;
use crate::write::markup::scan::PartKind;

/// An attribute the save wrote, placed in the part made: the page of the part it is on and the ordinal its element has there, and which
/// attribute it is. What the check of the bytes made reads back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) struct EditedTag {
    pub(in crate::write) kind: PartKind,
    pub(in crate::write) page: usize,
    pub(in crate::write) ordinal: u32,
    pub(in crate::write) ns: Ns,
    pub(in crate::write) local: &'static str,
}

impl EditedTag {
    /// The order the check goes in: the tags of one part, then of one page, then of one element come together.
    pub(in crate::write) fn key(&self) -> (bool, usize, u32) {
        (self.kind == PartKind::Styles, self.page, self.ordinal)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/changes/edited_tag/tests.rs"]
mod tests;
