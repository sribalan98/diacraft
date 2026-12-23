//! A row of a section as a reader of shape data, of hyperlinks, of a connector's route or of a container sees it: the cells of the effective row, each read by name as the picture reads it ([`Worked::number_of`](crate::draw::sheet::worked::Worked::number_of), [`Worked::text_of`](crate::draw::sheet::worked::Worked::text_of)), so that a cell that holds a formula and no saved value is what its formula works out to.

use diacraft_doc::{CellAddr, CellName, EffectiveRow, Resolved, RowKey, SectionKey, SheetRef};

use super::Worked;

/// A row of a section as a reader of shape data, of hyperlinks, of a connector's route or of a container sees it: the cells of the effective row, each read by name as the picture reads it
/// ([`Worked::number_of`](crate::draw::sheet::worked::Worked::number_of), [`Worked::text_of`](crate::draw::sheet::worked::Worked::text_of)), so that a cell that holds a formula and no saved value is what its formula works out to. Made by [`Worked::row`](crate::draw::sheet::worked::Worked::row).
pub struct RowView<'r, 'a> {
    pub(super) worked: &'r Worked<'a>,
    pub(super) sheet: &'r SheetRef,
    pub(super) section: &'r SectionKey,
    pub(super) row: &'r EffectiveRow<'a>,
}

impl<'r, 'a> RowView<'r, 'a> {
    /// The cell `name` of the row as the resolver found it, `None` when the row has none.
    pub fn found(&self, name: &str) -> Option<&'r Resolved<'a>> {
        self.row.cells.iter().find(|(n, _)| n.as_str() == name).map(|(_, r)| r)
    }

    /// The address of the row's cell `name`.
    fn addr(&self, name: &CellName) -> CellAddr {
        CellAddr { section: Some(self.section.clone()), row: Some(self.row.key.clone()), cell: name.clone() }
    }

    /// The number the cell holds: saved, or worked out for a cell that holds a formula and no saved value ([`Worked::number_of`](crate::draw::sheet::worked::Worked::number_of)). `None` for a cell the row lacks.
    pub fn number(&self, name: &str) -> Option<f64> {
        let (cell, found) = self.row.cells.iter().find(|(n, _)| n.as_str() == name)?;
        self.worked.number_of(self.sheet, &self.addr(cell), found)
    }

    /// The text the cell holds: saved, or worked out ([`Worked::text_of`](crate::draw::sheet::worked::Worked::text_of)). `None` for a cell the row lacks and one that holds no value.
    pub fn text(&self, name: &str) -> Option<String> {
        let (cell, found) = self.row.cells.iter().find(|(n, _)| n.as_str() == name)?;
        self.worked.text_of(self.sheet, &self.addr(cell), found)
    }

    /// The unit of the cell: the one on the cell that holds its value, and for a cell that holds no saved value the one on the cell that holds its formula.
    pub fn unit(&self, name: &str) -> Option<&'a str> {
        let found = self.found(name)?;
        match found.value.cell {
            Some(cell) => cell.unit.as_deref(),
            None => found.formula.cell.and_then(|c| c.unit.as_deref()),
        }
    }

    /// The key of the row.
    pub fn key(&self) -> &'r RowKey {
        &self.row.key
    }
}
