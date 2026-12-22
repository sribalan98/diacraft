//! One section of the outline.

use diacraft_doc::{DisplaySection, RowKey, SectionKey, SectionKind};

/// What is at a place of a section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Header,
    /// A cell of the section itself (Geometry's five), the nth.
    Flag(usize),
    /// The nth cell of a display group.
    Cell(usize),
    Titles,
    /// The nth listed row.
    Row(usize),
    /// How many rows are not listed.
    Note,
}

/// One section of the outline.
#[derive(Clone, Debug)]
pub struct SectionInfo {
    /// What an answer calls the section: the spelling a reference uses (`Geometry2`, `Prop`, `User`) for a section of rows, the label for a display group.
    pub name: String,
    /// What the window titles it (`Geometry 2`, `Line Gradient Stops`, `Shape Data`).
    pub label: String,
    /// A Geometry section's `IX`.
    pub ix: Option<u32>,
    /// The table's entry, none for a section the table does not list.
    pub display: Option<&'static DisplaySection>,
    /// The section of rows: where its rows are looked up. `None` for a display group.
    pub key: Option<SectionKey>,
    /// The cells of a display group, or of Other Cells: their names, one line each.
    pub cells: Vec<String>,
    /// The rows listed, in order.
    pub rows: Vec<RowKey>,
    /// The rows the section holds, listed or not.
    pub rows_total: usize,
    /// The rows not listed (the section is past the budget).
    pub unlisted: usize,
    /// The titles of the columns of a section of rows: the cells the table lists for it (after the section's own), then any other cell a row holds.
    pub columns: Vec<String>,
    /// The cells of the section itself that come before its columns: five for Geometry.
    pub flags: Vec<&'static str>,
    pub first_line: u64,
    pub lines: u64,
    pub can_add_rows: bool,
    pub can_delete: bool,
}

impl SectionInfo {
    pub fn kind(&self) -> SectionKind {
        if self.key.is_some() { SectionKind::Rows } else { SectionKind::Cells }
    }

    /// What is at line `offset` of the section, or `None` past it.
    pub fn at(&self, offset: u64) -> Option<Slot> {
        if offset >= self.lines {
            return None;
        }
        let at = usize::try_from(offset).ok()?;
        if at == 0 {
            return Some(Slot::Header);
        }
        if self.key.is_none() {
            return Some(Slot::Cell(at - 1));
        }
        let flags = self.flags.len();
        if at <= flags {
            return Some(Slot::Flag(at - 1));
        }
        if at == flags + 1 {
            return Some(Slot::Titles);
        }
        let row = at - flags - 2;
        Some(if row < self.rows.len() { Slot::Row(row) } else { Slot::Note })
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/sheetview/outline/section_info/tests.rs"]
mod tests;
