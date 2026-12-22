//! The cells one build writes, by the shape's `ID`, made in one batch with one recalculation ([`Writes::commit`]).

use super::page_shapes;
use crate::draw::{self, Problem, require_shape};
use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, ShapeRef, SheetRef, WriteOrigin};
use std::collections::HashMap;

/// The cells one build writes, by the shape's `ID`, made in one batch with one recalculation ([`Writes::commit`]).
#[derive(Default)]
pub(crate) struct Writes {
    cells: Vec<(u32, CellAddr, Cell)>,
}

impl Writes {
    pub(crate) fn put(&mut self, id: u32, addr: CellAddr, cell: Cell) {
        self.cells.push((id, addr, cell));
    }

    /// A cell of the shape's own, not in a row.
    pub(crate) fn direct(&mut self, id: u32, name: &str, cell: Cell) {
        self.put(id, CellAddr::direct(name), cell);
    }

    /// Makes the writes on page `page`, all or none, and works out again what reads them. A shape that is not on the page is refused.
    pub(crate) fn commit(self, doc: &mut Document, page: u32) -> Result<(), Problem> {
        if self.cells.is_empty() {
            return Ok(());
        }
        let at = page_shapes(doc, page);
        let mut batch = Vec::with_capacity(self.cells.len());
        let mut changed = Vec::with_capacity(self.cells.len());
        for (id, addr, cell) in self.cells {
            let sheet = SheetRef::Shape(require_at(doc, page, &at, id)?);
            changed.push((sheet.clone(), addr.clone()));
            batch.push((sheet, CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce }));
        }
        doc.write_batch(batch).map_err(|e| Problem::failed(format!("the build could not be written: {e}")))?;
        draw::drop_scale::recalculate(doc, page, changed)
    }
}

/// The place of shape `id` on the page, or why there is none, in the words of `require_shape`.
fn require_at(doc: &Document, page: u32, at: &HashMap<u32, ShapeRef>, id: u32) -> Result<ShapeRef, Problem> {
    match at.get(&id) {
        Some(found) => Ok(found.clone()),
        None => require_shape(doc, page, id),
    }
}
