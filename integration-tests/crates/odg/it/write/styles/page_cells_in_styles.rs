//! Style sheets that hold page cells: a VSDX file's root style gives the pages their margins, orientation and size, and no ODF style says a page's. They ride in DiaCraft's
//! document file with the rest of the sheet, and the page keeps the layout the markup gives it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Links, Sheet, Style, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::model::document::model_write::blank;
use crate::write::plan::write_core::{open_bytes, real};

/// The cells a page layout holds, each with a value no page of the drawing has.
const PAGE_CELLS: [(&str, &str); 7] = [
    ("PageWidth", "4"),
    ("PageHeight", "5"),
    ("PageLeftMargin", "0.25"),
    ("PageRightMargin", "0.35"),
    ("PageTopMargin", "0.45"),
    ("PageBottomMargin", "0.55"),
    ("PrintPageOrientation", "2"),
];

/// Puts the cell `name` of the value `text` on the style sheet at `place` of `doc`.
fn put(doc: &mut Document, place: usize, name: &str, text: &str) {
    let style = Arc::make_mut(doc.styles.get_mut(place).unwrap());
    Arc::make_mut(&mut style.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(text)));
}

fn saved(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

fn read_back(bytes: &[u8]) -> Document {
    read(bytes, &Limits::default()).unwrap().0
}

/// The page cells of `sheet`, by name and value.
fn page_cells(sheet: &Sheet) -> Vec<(String, String)> {
    PAGE_CELLS.iter().filter_map(|(name, _)| Some(((*name).to_owned(), sheet.cells.get(*name)?.value.as_ref()?.text().to_owned()))).collect()
}

/// Each page cell alone in the root style is written and read back, and the page keeps its own layout.
#[test]
fn a_root_style_with_one_page_cell_is_written_and_read_back() {
    let plain = blank(2);
    let layout = page_cells(&read_back(&saved(&plain)).pages.get(0).unwrap().sheet);
    for (name, value) in PAGE_CELLS {
        let mut doc = plain.clone();
        put(&mut doc, 0, name, value);
        let back = read_back(&saved(&doc));
        assert_eq!(back.styles.get(0).unwrap().sheet, doc.styles.get(0).unwrap().sheet, "{name}: the root style is whole");
        assert_eq!(page_cells(&back.pages.get(0).unwrap().sheet), layout, "{name}: the page keeps the layout the markup gives it");
    }
}

/// All of them at once, in the root and in a style sheet after it, one of them a formula; a second save of the drawing read again, a save of it with no change and one after an edit all hold them.
#[test]
fn style_sheets_with_page_cells_are_saved_again_and_after_an_edit() {
    let mut doc = blank(2);
    let links = Links { line: Some(0), fill: Some(0), text: Some(0) };
    let sheet = Sheet { links, ..Sheet::default() };
    doc.styles.push(Arc::new(Style { id: 1, name: Some("Box".into()), name_u: Some("Box".into()), sheet: Arc::new(sheet), ..Style::default() }));
    for (name, value) in PAGE_CELLS {
        put(&mut doc, 0, name, value);
        put(&mut doc, 1, name, value);
    }
    let formula = Cell::with_formula("GUARD(0.125 in)", Some(Value::from_text("0.125")));
    Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(1).unwrap()).sheet).cells.insert(CellName::new("PageLeftMargin"), formula);
    let wanted = |back: &Document, what: &str| {
        for at in 0..2 {
            assert_eq!(back.styles.get(at).unwrap().sheet, doc.styles.get(at).unwrap().sheet, "{what}: style sheet {at}");
        }
    };
    let opened = open_bytes(saved(&doc));
    wanted(&opened.doc, "read back");
    wanted(&read_back(&saved(&opened.doc)), "written again from the model read");
    let untouched = real(&opened.doc, &opened.bytes, &opened.index).unwrap();
    assert!(!untouched.edited && untouched.bytes == opened.bytes, "a save with no change is no edit");
    let mut moved = opened.doc.clone();
    let page = Arc::make_mut(moved.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text("2.5")).with_unit("IN"));
    let after = real(&moved, &opened.bytes, &opened.index).unwrap();
    assert!(after.edited, "the shape moved");
    wanted(&read_back(&after.bytes), "after an edit");
}
