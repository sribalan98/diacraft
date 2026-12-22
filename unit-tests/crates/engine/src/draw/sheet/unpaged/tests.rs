use diacraft_doc::Value;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

use super::*;

/// What the tests change: the master shape's `Width`, the style's `LineWeight`, and the document's `User.Rate`.
struct Spec<'a> {
    width: &'a str,
    line: &'a str,
    rate: Option<(&'a str, &'a str)>,
    instance: bool,
}

fn drawing(c: &Spec<'_>) -> Document {
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).cell("Width", c.width).formula("Height", "Width*2", "4"));
    let style = StyleBuilder::new().name("S1").formula("LineWeight", c.line, "2");
    let page = if c.instance { PageBuilder::new().shape(ShapeBuilder::new(10).master(1)) } else { PageBuilder::new() };
    let mut doc = DocBuilder::new().master(1, master).style(1, style).page(1, page).build();
    let other = CellAddr::in_row("User", None, RowKey::name("Other"), "Value");
    Arc::make_mut(&mut doc.sheet).set_cell(&other, Cell::with_formula("2*2", Some(Value::from_text("4")))).unwrap();
    if let Some((text, formula)) = c.rate {
        let cell = Cell::with_formula(formula, Some(Value::from_text(text)));
        Arc::make_mut(&mut doc.sheet).set_cell(&rate(), cell).unwrap();
    }
    doc
}

fn plain() -> Spec<'static> {
    Spec { width: "2", line: "1+1", rate: Some(("2", "1+1")), instance: false }
}

fn rate() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name("Rate"), "Value")
}

#[test]
fn a_call_that_wrote_nothing_on_these_sheets_leaves_nothing() {
    let before = drawing(&plain());
    assert_eq!(changes(&before, &before.clone()), []);
    assert_eq!(changes(&before, &drawing(&plain())), [], "two copies that are equal cell by cell, though not the same allocation");
}

#[test]
fn a_sheet_that_holds_no_formula_is_left_out() {
    let mut before = DocBuilder::new().page(1, PageBuilder::new()).build();
    let mut after = before.clone();
    Arc::make_mut(&mut after.sheet).set_cell(&rate(), Cell::constant(Value::from_text("3"))).unwrap();
    assert_eq!(changes(&before, &after), [], "what was written to a sheet with no formula is exact, and nothing on it reads it");
    Arc::make_mut(&mut before.sheet).set_cell(&rate(), Cell::with_formula("1+1", Some(Value::from_text("2")))).unwrap();
    assert_eq!(changes(&before, &after), [], "the sheet is judged by what it holds now");
}

#[test]
fn a_cell_written_or_taken_away_on_the_document_or_a_style_is_found() {
    let before = drawing(&plain());
    let written = drawing(&Spec { rate: Some(("5", "2+3")), ..plain() });
    assert_eq!(changes(&before, &written), [(SheetRef::Document, rate())]);
    let gone = drawing(&Spec { rate: None, ..plain() });
    assert_eq!(changes(&before, &gone), [(SheetRef::Document, rate())], "the cell of a row that went changed too: what reads it reads nothing now");
    let styled = drawing(&Spec { line: "2+2", ..plain() });
    assert_eq!(changes(&before, &styled), [(SheetRef::Style(1), CellAddr::direct("LineWeight"))]);
}

#[test]
fn the_shape_of_a_master_is_found_only_when_no_page_holds_an_instance_of_it() {
    let want = (SheetRef::Shape(ShapeRef { owner: Owner::Master(1), path: vec![0] }), CellAddr::direct("Width"));
    let changed = |instance: bool| changes(&drawing(&Spec { instance, ..plain() }), &drawing(&Spec { instance, width: "3", ..plain() }));
    assert_eq!(changed(false), [want]);
    assert_eq!(changed(true), [], "a page that holds an instance works the master's cell out, and this does not");
}
