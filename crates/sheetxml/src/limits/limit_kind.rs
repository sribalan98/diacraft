//! A cap this codec applies.

/// A cap this codec applies. Each has a class word and the number that was passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    /// Cells in the whole document.
    Cells,
    /// Cells directly under one sheet, section or row.
    CellsInOnePlace,
    /// Sections in one sheet.
    SectionsInASheet,
    /// Rows in one section.
    RowsInASection,
    /// A cell, section or row name past `MAX_NAME_BYTES`.
    NameBytes,
    /// XML items (elements, attributes and text nodes) modelled or kept, over the whole document.
    Items,
    /// Bytes of memory the document would hold, charged by the real size of what is built (`SheetReader::with_bytes`).
    Bytes,
}

impl LimitKind {
    /// The class word.
    #[must_use]
    pub fn class(self) -> &'static str {
        match self {
            LimitKind::Cells => "too_many_cells",
            LimitKind::CellsInOnePlace => "too_many_cells_in_one_place",
            LimitKind::SectionsInASheet => "too_many_sections_in_a_sheet",
            LimitKind::RowsInASection => "too_many_rows_in_a_section",
            LimitKind::NameBytes => "name_too_long",
            LimitKind::Items => "too_many_items",
            LimitKind::Bytes => "too_much_memory",
        }
    }

    /// What the cap counts, in words: `cells`, `cells in one sheet, section or row`.
    #[must_use]
    pub fn what(self) -> &'static str {
        match self {
            LimitKind::Cells => "cells",
            LimitKind::CellsInOnePlace => "cells in one sheet, section or row",
            LimitKind::SectionsInASheet => "sections in one sheet",
            LimitKind::RowsInASection => "rows in one section",
            LimitKind::NameBytes => "bytes in a cell, section or row name",
            LimitKind::Items => "XML items kept in the document",
            LimitKind::Bytes => "bytes of memory to read the file",
        }
    }
}
