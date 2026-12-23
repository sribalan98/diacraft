//! The face a run of a shape's text is set in, read from the cells in one place: for the renderer that draws the run, and for whatever must
//! say what the renderer draws it in (the window's Font box, `shape.formatting`).
//!
//! The rule is ([`run_font`]). The name is the document's, or the theme's,
//! as it is written: Calibri stays Calibri where Carlito draws it. Which face draws a name is the font database's choice (`FontDb::resolve`:
//! the name, then its stand-in, then the default), not read here.

mod generic_family;

pub use generic_family::{GenericFamily, generic_family};

use diacraft_doc::{CellAddr, Document, Reading, RowKey, SectionKey, SheetRef};

use crate::cells::read::{Cx, eval_ctx};

/// Reads the faces the renderer sets text in, from a document, as the renderer reads them. Made by [`with_face_reader`].
pub struct FaceReader<'x, 'a, 'c> {
    cx: &'x Cx<'a, 'c>,
}

impl FaceReader<'_, '_, '_> {
    /// The face the cells of the `Character` row `run` of `shape` name for its text, as the renderer reads them (`run_font`): `None` when no
    /// cell names one, and the renderer then draws the font database's default (`FontDb::default_family` names it). A shape that is not in the
    /// document reads as one with no cells, and names none.
    pub fn named_font(&self, shape: &diacraft_doc::ShapeRef, run: u32) -> Option<String> {
        let name = run_font(self.cx, &SheetRef::Shape(shape.clone()), run);
        (!name.is_empty()).then_some(name)
    }
}

/// A cell of a row of a section.
pub(crate) fn row_cell(section: &str, ix: u32, name: &str) -> CellAddr {
    CellAddr { section: Some(SectionKey::new(section, None)), row: Some(RowKey::Ix(ix)), cell: diacraft_doc::CellName::new(name) }
}

/// A face name cell: `0` and empty say none is specified.
pub(crate) fn face_name(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr) -> String {
    let name = cx.text_at(at, addr).map(|t| t.to_string()).unwrap_or_default();
    if name == "0" { String::new() } else { name }
}

/// The face the run `ix` of the shape `at` names for its text, as its `Font` cell is found by inheritance. Empty when that cell holds 0 or nothing
/// or no cell is found. A cell that holds the theme marker and gets no face from a theme reads the root style's.
/// **The one function the renderer's layout and the readers of [`FaceReader`] both use.**
///
/// The `Font` cell is found through the shape's own cells, its master and the style chain, and a shape that
/// finds none takes the root style's. For the theme marker `calc` runs the cell's own `THEMEVAL` call. A name that is empty or 0 names no
/// face wherever the cell was found, the root style included, and neither the root style's `Font`, the font table nor the
/// theme stands in for it: the reference app draws such a run in a default face, and the layout asks the font database for its
/// default (`FontDb::resolve("")`, `FontDb::default_family`).
pub(crate) fn run_font(cx: &Cx<'_, '_>, at: &SheetRef, ix: u32) -> String {
    let cell = row_cell("Character", ix, "Font");
    let font = face_name(cx, at, &cell);
    if font.is_empty() && holds_marker(cx, at, &cell) {
        return face_name(cx, &SheetRef::Style(0), &cell);
    }
    font
}

/// Whether the cell, found by inheritance, holds the theme marker and so no value of its own.
fn holds_marker(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr) -> bool {
    cx.res.resolve_or_root(at, addr).and_then(|found| found.value.cell?.value.as_ref()).is_some_and(|value| value.reading() == Reading::Themed)
}

/// Runs `read` with a [`FaceReader`] of `doc`. The theme's answers are kept for as long as the reader lives, so many reads share them; the steps
/// `calc` may spend on them are the renderer's own bound for a frame.
pub fn with_face_reader<R>(doc: &Document, read: impl FnOnce(&FaceReader<'_, '_, '_>) -> R) -> R {
    let mut ctx = eval_ctx();
    let cx = Cx::new(doc, &mut ctx);
    read(&FaceReader { cx: &cx })
}
