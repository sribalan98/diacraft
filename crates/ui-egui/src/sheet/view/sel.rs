//! A cell or a row of a sheet, by what names it and not by its place: a place changes when lines are folded or sections are hidden.

use diacraft_engine::doc::RowKey;

/// A cell or a row of a sheet, by what names it and not by its place: a place changes when lines are folded or sections are hidden.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sel {
    /// A cell: of a display group (no row), of a section's own cells (Geometry's five: a section of rows and no row), or of a row.
    Cell { section: String, row: Option<RowKey>, cell: String },
    /// A whole row of a section of rows.
    Row { section: String, row: RowKey },
    /// A section's header: the keys fold it (Space or Enter).
    Header { section: String },
}

impl Sel {
    pub fn section(&self) -> &str {
        match self {
            Sel::Cell { section, .. } | Sel::Row { section, .. } | Sel::Header { section } => section,
        }
    }
}
