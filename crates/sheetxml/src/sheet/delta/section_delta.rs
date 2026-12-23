//! A section the reader would not rebuild as it is.

use diacraft_doc::{Row, RowKey, Section};

use super::CellDelta;

/// A section the reader would not rebuild as it is.
#[derive(Clone, Debug, PartialEq)]
pub struct SectionDelta<'a> {
    /// The model's section.
    pub section: &'a Section,
    /// The reader would rebuild no section of this key: the section is written whole.
    pub new: bool,
    /// The section's own cells (a `Geometry` section's flags) that differ, and those the reader would rebuild that the model lacks.
    pub cells: CellDelta<'a>,
    /// The section's own index, flag, attributes or unknown nodes differ from the reader's.
    pub attributes: bool,
    /// The rows the reader would not rebuild as they are, in the section's order: a row of a key the reader has no row of, or one that differs
    /// in anything it keeps. A row with no key is always among them (a key is how a reader finds a row again).
    pub rows: Vec<&'a Row>,
    /// The keys of rows the reader would rebuild and the model lacks.
    pub removed_rows: Vec<RowKey>,
    /// The rows both hold are in another order in the model: the section is better written whole than row by row.
    pub reordered: bool,
}

impl SectionDelta<'_> {
    /// Whether nothing of the section is to be written: the reader rebuilds it as it is.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.new && self.cells.is_empty() && !self.attributes && self.rows.is_empty() && self.removed_rows.is_empty() && !self.reordered
    }
}
