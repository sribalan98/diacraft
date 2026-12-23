//! S-R8: a **page-sized** master takes the page's size and stands on its middle wherever it is dropped, whatever the stencil. The master says so itself:
//! its shape's size and pin are the page's formulas ([`CELLS`]), which a master of a stencil file or of the drawing holds as the built-in one does. The drops of a built-in master
//! ([`crate::draw::drop_shape_from`]) and of a stencil file's master ([`crate::stencil::drop_opened_following`]) both end here, so that every command that drops a master, and the preview of a drag,
//! gives the same shape.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, SheetRef, Value};

use crate::draw::{DropInfo, Problem};

/// The size and the pin of a page-sized master's shape: the page's size, and its middle. The built-in masters are written with these, and a master that holds them all is page-sized.
pub(crate) const CELLS: [(&str, &str); 4] = [
    ("Width", "GUARD(ThePage!PageWidth)"),
    ("Height", "GUARD(ThePage!PageHeight)"),
    ("PinX", "GUARD(ThePage!PageWidth*0.5)"),
    ("PinY", "GUARD(ThePage!PageHeight*0.5)"),
];

/// Whether the shape of the master `master` of `doc` holds the formulas of a page-sized master.
fn is_page_sized(doc: &Document, master: u32) -> bool {
    let Some(shape) = doc.master(master).and_then(|m| m.shapes.iter().find(|s| !s.del)) else { return false };
    CELLS.iter().all(|(name, formula)| shape.sheet.cell(name).and_then(|c| c.formula.text()) == Some(*formula))
}

/// After a drop made the instance `info` says, on `page`: an instance of a page-sized master is given the page's formulas with their values, and **what reads them is worked out** (the local pin,
/// the text block, the margin handles, the geometry): the drop writes its own pin over the master's, and what the instance inherits otherwise keeps the master's values. `info` then says that
/// the shape stands where its page puts it, at the size the page gives it, so that no caller snaps it or moves it (its cells are `GUARD`ed), and the page is not grown round a frame dropped off its
/// middle. Any other instance is left as it is.
pub(crate) fn stand(doc: &mut Document, page: u32, info: &mut DropInfo) -> Result<(), Problem> {
    if !is_page_sized(doc, info.master) {
        return Ok(());
    }
    let Some(held) = doc.page(page) else { return Ok(()) };
    let number = |name: &str| held.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
    let (Some(width), Some(height)) = (number("PageWidth"), number("PageHeight")) else { return Ok(()) };
    let Some(at) = doc.find_shape(Owner::Page(page), info.id) else { return Ok(()) };
    let Some(shape) = crate::draw::shape_mut(doc, page, &at.path) else { return Ok(()) };
    let sheet = Arc::make_mut(&mut shape.sheet);
    let mut written = Vec::new();
    // The values, in the order of `CELLS`.
    for ((name, formula), value) in CELLS.into_iter().zip([width, height, width * 0.5, height * 0.5]) {
        let addr = CellAddr::direct(name);
        // The names are the page-sized master's own, so the model refuses none; a drawing that deleted one keeps its cells as they were.
        match sheet.set_cell(&addr, Cell::with_formula(formula, Value::from_number(value)).with_unit("IN")) {
            Ok(_) => written.push((SheetRef::Shape(at.clone()), addr)),
            Err(why) => log::warn!("a page-sized master's cell at {addr:?} was refused: {why}"),
        }
    }
    crate::draw::drop_scale::recalculate(doc, page, written)?;
    (info.width, info.height, info.page_sized) = (width, height, true);
    Ok(())
}
