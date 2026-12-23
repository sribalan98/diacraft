//! Whether steps of a history were let go, read by the tests.

use super::History;

impl History {
    /// Whether older undo steps were let go for the bytes they hold.
    pub fn undo_was_cut(&self) -> bool {
        self.undo_cut
    }

    /// Whether older redo steps were let go for the bytes they hold.
    pub fn redo_was_cut(&self) -> bool {
        self.redo_cut
    }

    /// Whether undo steps were let go of to keep the drawing within its memory.
    #[cfg(test)]
    pub(crate) fn drawing_was_cut(&self) -> bool {
        self.drawing_cut
    }
}
