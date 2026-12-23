//! Documents and sessions in known states.
// A fixture that cannot be built must fail its test, like an assertion; the shipped-code ban on
// panicking (AGENTS.md, Never crash) is for code that runs for users.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "test support: a broken fixture must fail the test that builds it")]

use std::sync::Arc;

use diacraft_doc::{CellName, Document};
use diacraft_engine::Session;
use serde_json::json;

/// The primitive US Letter landscape model, before a template supplies its page setup.
pub fn blank_document() -> Document {
    Document::new_blank()
}

/// `doc` whose root style (`ID` 0) holds, of the text cells a new drawing states ([`diacraft_doc::root_text`]), only `VerticalAlign` and the `Size` and `Color` of the first `Character`
/// row, and no `Paragraph` section. The margins of the text block, and every other cell, stay. For the pins of a model whose root states no more than that (the stamps of `sheetxml`, the
/// fingerprints of `engine` and the bytes of `native`), and for the `odg` test that the cells taken out change no part another program reads.
pub fn without_root_text_cells(mut doc: Document) -> Document {
    if let Some(at) = doc.styles.iter().position(|style| style.id == 0)
        && let Some(root) = doc.styles.get_mut(at)
    {
        let sheet = Arc::make_mut(&mut Arc::make_mut(root).sheet);
        // The cells that stay: the vertical alignment, and the size and colour of the first run.
        let held_before = |cell: &diacraft_doc::root_text::RootCell| {
            matches!((cell.section, cell.name), (None, "VerticalAlign") | (Some("Character"), "Size" | "Color"))
        };
        for cell in diacraft_doc::root_text::CELLS.iter().filter(|cell| !held_before(cell)) {
            sheet.remove_cell(&cell.addr());
        }
        sheet.remove_sections(|section| section.name.as_str() == "Paragraph");
    }
    doc
}

/// `doc` without the text cells that [`without_root_text_cells`] takes out, and without `DropOnPageScale` in the root style (`ID` 0); nothing else is touched. For the pins of a model
/// whose root holds neither: the stamps of `sheetxml`, the fingerprints of `engine` and the bytes of `native`.
pub fn without_root_factor(doc: Document) -> Document {
    let mut doc = without_root_text_cells(doc);
    if let Some(at) = doc.styles.iter().position(|style| style.id == 0)
        && let Some(root) = doc.styles.get_mut(at)
    {
        Arc::make_mut(&mut Arc::make_mut(root).sheet).cells.remove(&CellName::new("DropOnPageScale"));
    }
    doc
}

/// `doc` with the `PageScale` and `DrawingScale` cells of every page in decimal inches (`IN`) where they are in fractional inches (`IN_F`); nothing else is touched. For the pins of a new
/// drawing's model in decimal units (the stamps of `sheetxml`, the fingerprints of `engine`), for the VSDX bytes that `vsdx` pins, and for the template files, which hold `IN`.
pub fn with_decimal_inch_scale(mut doc: Document) -> Document {
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get_mut(at) else { continue };
        for name in ["PageScale", "DrawingScale"] {
            let fractional = page.sheet.cell(name).is_some_and(|c| c.unit.as_deref() == Some("IN_F"));
            if fractional && let Some(cell) = Arc::make_mut(&mut Arc::make_mut(page).sheet).cells.get_mut(&CellName::new(name)) {
                cell.unit = Some(Arc::from("IN"));
            }
        }
    }
    doc
}

/// `doc` with the print margins of every page set to 0: a new drawing with no band of paper kept at the edges, so that a sheet of its paper holds the whole paper's length of page. For the tests
/// whose figures are of Auto Size's whole sheets of paper, and for the pins of a model or of bytes that are of a page with no margins.
pub fn without_page_margins(mut doc: Document) -> Document {
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get_mut(at) else { continue };
        for name in ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"] {
            if page.sheet.cell(name).is_some()
                && let Some(cell) = Arc::make_mut(&mut Arc::make_mut(page).sheet).cells.get_mut(&CellName::new(name))
            {
                cell.value = Some(diacraft_doc::Value::from_text("0"));
            }
        }
    }
    doc
}

/// A session whose document is blank: `file.new` has run, so it has one page, no undo steps and a
/// one-entry journal.
pub fn blank_session() -> Session {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({})).expect("file.new works on a new session");
    session
}

/// A deterministic US Letter landscape fixture with the standard stencils, no file and no undo history.
/// Its geometry and initial stencil inventory do not depend on the regional blank drawing.
///
/// **It is on the memory budget of the process**, as the window's own session is (the window's tests read the figures of the process's budget, `diacraft_engine::memory`). The engine's
/// tests, which run together in one process, make theirs with [`landscape_session_on`] and a budget of their own.
pub fn landscape_session() -> Session {
    landscape_session_on(diacraft_engine::memory::Budget::process())
}

/// [`landscape_session`] on `budget`.
pub fn landscape_session_on(budget: diacraft_engine::memory::Budget) -> Session {
    Session::with_test_document_on(budget, diacraft_engine::snap::blank_drawing()).expect("a fixed landscape test page")
}

/// [`landscape_session_on`] with no print margins ([`without_page_margins`]).
pub fn borderless_session_on(budget: diacraft_engine::memory::Budget) -> Session {
    Session::with_test_document_on(budget, without_page_margins(diacraft_engine::snap::blank_drawing())).expect("a fixed landscape test page")
}
