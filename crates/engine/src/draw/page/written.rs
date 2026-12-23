//! What a command that writes cells of a page does after the write: the cells that read them are worked out in the same edit.

use diacraft_calc::Changes;
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Resolver, Sheet, SheetRef};

use crate::draw::settle::{route_recalculated, settle_kept};
use crate::draw::{Problem, write_cells};

/// Writes of cells, each with its sheet and its address.
pub(in crate::draw) type Writes = Vec<(SheetRef, CellAddr, CellEdit)>;

/// Writes `writes`, cells of page `page` (of its own sheet or of its shapes), and works out in the same edit the cells that read them and no others, then routes again the
/// connectors glued to a shape that a reader moved or resized. The cells written hold their values and are not worked out. With no write nothing is done.
pub(in crate::draw) fn write_and_settle(doc: &mut Document, page: u32, writes: Writes) -> Result<(), Problem> {
    if writes.is_empty() {
        return Ok(());
    }
    write_then_settle(doc, page, Vec::new(), writes)
}

/// Writes `writes`, lists of layers of shapes just added to page `page`, after the layers the join made, whose cells are `made`. What reads a
/// layer made is worked out in the same edit; so is what reads a list, where a formula of one of the shapes, or of the master shape it inherits from, names `LayerMember`.
/// With no layer made and no such formula the drop works nothing out for its lists.
pub(in crate::draw) fn write_joined(doc: &mut Document, page: u32, made: Vec<(SheetRef, CellAddr)>, writes: Writes) -> Result<(), Problem> {
    if made.is_empty() && !writes.iter().any(|(sheet, ..)| reads_its_list(doc, sheet)) {
        return write_cells(doc, writes);
    }
    write_then_settle(doc, page, made, writes)
}

/// Writes `writes` and works out what reads them and `written`, cells of the page already written in this edit.
fn write_then_settle(doc: &mut Document, page: u32, mut written: Vec<(SheetRef, CellAddr)>, writes: Writes) -> Result<(), Problem> {
    written.extend(writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())));
    let was = doc.clone();
    write_cells(doc, writes)?;
    settle_kept(doc, page, &Changes { cells: written, only_if_read: true, ..Changes::default() })?;
    route_recalculated(doc, &was, page)
}

/// Whether a formula of the shape at `sheet`, or of the master shape it inherits from, names `LayerMember` in any letter case.
fn reads_its_list(doc: &Document, sheet: &SheetRef) -> bool {
    let SheetRef::Shape(at) = sheet else { return false };
    let own = doc.shape(at).map(|shape| &*shape.sheet);
    let step = Resolver::new(doc).master_step(at).ok().flatten();
    let master = step.and_then(|step| doc.shape(&step.shape)).map(|shape| &*shape.sheet);
    own.into_iter().chain(master).any(names_the_list)
}

fn names_the_list(sheet: &Sheet) -> bool {
    const NAME: &[u8] = b"LayerMember";
    let names = |cell: &Cell| cell.formula.text().is_some_and(|text| text.as_bytes().windows(NAME.len()).any(|word| word.eq_ignore_ascii_case(NAME)));
    sheet.cells.values().any(names)
        || sheet.sections.iter().any(|section| section.cells.values().any(names) || section.rows.iter().any(|row| row.cells.values().any(names)))
}
