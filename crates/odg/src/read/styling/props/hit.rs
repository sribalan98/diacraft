//! One answer of a view: where the value was found.

use super::super::styles::Found;

/// One answer of a view: where the value was found.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hit {
    pub found: Found,
    /// Which layer of the view, from 0.
    pub layer: usize,
}

impl Hit {
    /// How far the answer is: a nearer one wins a tie between two properties that feed one cell.
    pub(super) fn rank(&self) -> (usize, usize) {
        (self.layer, self.found.depth)
    }
}
