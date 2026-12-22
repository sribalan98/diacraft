//! What a master that is a line end holds, counted before it is built.

use super::SCALED;

/// What a master that is a line end holds, counted before it is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Survey {
    /// Shapes of the master, a group's members counted.
    pub shapes: usize,
    /// Rows of geometry over all of them: the work the master costs ([`crate::frames::limits::WORK_PER_END_ROW`] each).
    pub rows: usize,
    /// The master's `PatternFlags`.
    pub flags: u32,
    /// The master's `ID`.
    pub master: u32,
}

impl Survey {
    /// Whether the end is scaled with the drawing (`PatternFlags` 1024): it keeps the master's own size and ignores the line's weight.
    pub(crate) fn scaled(&self) -> bool {
        self.flags & SCALED != 0
    }
}
