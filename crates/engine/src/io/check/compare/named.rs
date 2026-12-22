//! What [`Compare::faces_named`](super::Compare::faces_named) looks for and has found.

use super::super::cells::{self, is_default};
use super::super::meter::Meter;
use diacraft_doc::{Document, Row};

/// What [`Compare::faces_named`](super::Compare::faces_named) looks for and has found.
pub(super) struct Named<'d> {
    pub(super) doc: &'d Document,
    /// The faces looked for, in lower case.
    pub(super) wanted: std::collections::HashSet<String>,
    /// Those a cell names.
    pub(super) named: std::collections::HashSet<String>,
    /// The table of the faces by `ID`, made at the first cell that names a face by a number, and paid for then.
    pub(super) table: Option<cells::FaceTable<'d>>,
}

impl<'d> Named<'d> {
    /// Reads the cells `face_cells` of `row`, a row that is not deleted. → `false` when the table by `ID` it had to make was past the budget, and nothing was read past it.
    pub(super) fn row(&mut self, row: &Row, face_cells: &[&str], meter: &Meter) -> bool {
        for cell in face_cells {
            let Some(value) = row.cells.get(*cell).and_then(|c| c.value.as_ref()) else { continue };
            let text = value.text();
            if matches!(value.reading(), diacraft_doc::Reading::Themed) || is_default(diacraft_doc::ValueKind::Font, text) {
                continue;
            }
            let by_number = if cells::face_number(text).is_some() {
                if self.table.is_none() {
                    if !meter.charge(self.doc.fonts.len()) {
                        return false;
                    }
                    self.table = Some(cells::FaceTable::of(self.doc));
                }
                self.table.as_ref().and_then(|table| table.face_of(text))
            } else {
                None
            };
            let face = by_number.unwrap_or_else(|| text.trim().to_ascii_lowercase());
            if self.wanted.contains(&face) {
                self.named.insert(face);
            }
        }
        true
    }

    /// Whether every face looked for is named.
    pub(super) fn all(&self) -> bool {
        self.named.len() >= self.wanted.len()
    }
}
