//! What the children of an element before one leave for it: how many of them the codec knew (the place of an unknown element is the number of known children before it), and which of the elements that an element holds only one of have been seen.

use super::ONCE;

/// What the children of an element before one leave for it: how many of them the codec knew (the place of an unknown element is the number of known children before
/// it), and which of the elements that an element holds only one of have been seen.
pub(in crate::model) struct ChildLoop {
    pub(super) known: u32,
    pub(super) seen: [bool; ONCE.len()],
}

impl ChildLoop {
    pub(in crate::model) fn new() -> ChildLoop {
        ChildLoop { known: 0, seen: [false; ONCE.len()] }
    }
}
