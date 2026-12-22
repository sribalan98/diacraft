//! The cells of a container that differ from what a reader would rebuild.

use diacraft_doc::{Cell, CellName};

/// The cells of a container that differ from what a reader would rebuild.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CellDelta<'a> {
    /// The cells to write: a cell the reader would not rebuild, or would rebuild otherwise (another formula, value, unit, error, content or
    /// attribute), in the order of their names.
    pub changed: Vec<(&'a CellName, &'a Cell)>,
    /// The names of cells the reader would rebuild and the model no longer has: they are to be said gone. (A name is a reference count or a
    /// static text, so these are copies, and the defaults need not outlive the delta: a caller builds them to compare and drops them.)
    pub removed: Vec<CellName>,
}

impl CellDelta<'_> {
    /// Whether the model holds exactly the cells the reader would rebuild: nothing is to be written.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.removed.is_empty()
    }
}
