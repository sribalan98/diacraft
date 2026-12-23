//! The page cells that are formulas (item 4): the page layout holds what each came to, and DiaCraft's document file the formula, for as long as the layout says its value.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Value};
use diacraft_odg::package::Package;
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::model::document::model_write::blank;
use crate::write::plan::write_core::{open_bytes, real};
use crate::write::styles::style_ids::replace_part;

/// The cells of the page's layout, each with a formula: some inherited, some of the page's own.
fn formulas() -> Vec<(&'static str, Cell)> {
    let inherited = |value: &str| Cell { formula: FormulaSlot::Inherit, ..Cell::constant(Value::from_text(value)).with_unit("IN") };
    let own = |formula: &str, value: &str| Cell::with_formula(formula, Some(Value::from_text(value))).with_unit("IN");
    vec![
        ("PageWidth", own("PageHeight*2", "10")),
        ("PageHeight", Cell::constant(Value::from_text("5")).with_unit("IN")),
        ("PageLeftMargin", inherited("0.25")),
        ("PageRightMargin", inherited("0.25")),
        ("PageTopMargin", own("PageHeight/10", "0.5")),
        ("PageBottomMargin", own("GUARD(0.5 in)", "0.5")),
    ]
}

fn with_formulas(doc: &mut Document, page: usize) {
    let sheet = &mut Arc::make_mut(doc.pages.get_mut(page).unwrap()).sheet;
    for (name, cell) in formulas() {
        Arc::make_mut(sheet).cells.insert(CellName::new(name), cell);
    }
}

fn saved(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

/// Asserts that the first page of `doc` holds every cell of [`formulas`] whole.
fn whole(doc: &Document, what: &str) {
    for (name, cell) in formulas() {
        assert_eq!(doc.pages.get(0).unwrap().sheet.cells.get(name), Some(&cell), "{what}: {name}");
    }
}

fn part(bytes: &[u8], name: &str) -> String {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    String::from_utf8(package.part(name).unwrap().to_vec()).unwrap()
}

#[test]
fn page_cells_that_are_formulas_are_written_as_values_and_read_back_whole() {
    let mut doc = blank(2);
    with_formulas(&mut doc, 0);
    let opened = open_bytes(saved(&doc));
    whole(&opened.doc, "read back");
    let layout = part(&opened.bytes, "styles.xml");
    for attribute in ["fo:page-width=\"10in\"", "fo:margin-left=\"0.25in\"", "fo:margin-top=\"0.5in\""] {
        assert!(layout.contains(attribute), "{attribute} is not in {layout}");
    }
    // Saved with no change, from the model read, and into the file after an edit of a shape.
    let untouched = real(&opened.doc, &opened.bytes, &opened.index).unwrap();
    assert!(!untouched.edited && untouched.bytes == opened.bytes, "a save with no change is no edit");
    whole(&read(&saved(&opened.doc), &Limits::default()).unwrap().0, "written again from the model read");
    let mut moved = opened.doc.clone();
    let shape = Arc::make_mut(Arc::make_mut(moved.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text("2.5")).with_unit("IN"));
    whole(&read(&real(&moved, &opened.bytes, &opened.index).unwrap().bytes, &Limits::default()).unwrap().0, "after an edit");
}

/// A save into a file whose page has plain cells writes the formulas a person gives them.
#[test]
fn page_cells_given_formulas_in_a_file_are_saved_into_it() {
    let opened = open_bytes(saved(&blank(2)));
    let mut doc = opened.doc.clone();
    with_formulas(&mut doc, 0);
    let written = real(&doc, &opened.bytes, &opened.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    whole(&read(&written.bytes, &Limits::default()).unwrap().0, "saved into the file");
}

/// Another program changes a margin of the layout: the page has that margin and no formula, and the others keep theirs.
#[test]
fn a_formula_whose_layout_says_another_value_is_let_go() {
    let mut doc = blank(1);
    with_formulas(&mut doc, 0);
    let bytes = saved(&doc);
    let layout = part(&bytes, "styles.xml");
    assert_eq!(layout.matches("fo:margin-left=\"0.25in\"").count(), 1, "{layout}");
    let changed = replace_part(&bytes, "styles.xml", &layout.replace("fo:margin-left=\"0.25in\"", "fo:margin-left=\"0.75in\""));
    let back = read(&changed, &Limits::default()).unwrap().0;
    let sheet = &back.pages.get(0).unwrap().sheet;
    let left = sheet.cells.get("PageLeftMargin").unwrap();
    assert_eq!((left.value.as_ref().and_then(Value::number), &left.formula), (Some(0.75), &FormulaSlot::Absent));
    assert_eq!(sheet.cells.get("PageRightMargin").unwrap().formula, FormulaSlot::Inherit);
}
