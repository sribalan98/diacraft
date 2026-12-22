//! What a layout does: shapes to move (with what they hold) and boxes to write.

use super::Write;

/// What a layout does: shapes to move (with what they hold) and boxes to write.
pub(in crate::draw::container) struct Plan {
    pub(super) moves: Vec<(u32, (f64, f64))>,
    pub(super) writes: Vec<Write>,
}

impl Plan {
    pub(in crate::draw::container) fn is_empty(&self) -> bool {
        self.moves.is_empty() && self.writes.is_empty()
    }
}
