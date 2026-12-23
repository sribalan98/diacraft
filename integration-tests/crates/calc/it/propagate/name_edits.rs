//! A cell that reads a shape by a name with spaces, by its master's name and its `ID`, or a row of `Controls` by its number, is worked out again when what it reads changes.
//! The tests go through the commit of an edit (`changes_between`, then `commit_changed`), which is the path of every editing command's
//! recalculation: the evaluator, the scanner of references and the index that says which cells to work out again must all find the same cell.

use std::sync::Arc;

use diacraft_calc::{Budget, EvalOptions, changes_between, commit, commit_changed};
use diacraft_doc::{CellAddr, CellEdit, Document, Lookup, Owner, RowKey, ShapeRef, SheetRef, WriteOrigin};
use diacraft_formula::parse;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn direct(name: &str) -> CellAddr {
    CellAddr::direct(name)
}

/// The shape at place `at` of page 1.
fn sheet(at: usize) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), u32::try_from(at).unwrap()))
}

/// A user cell with a formula and the saved value 0, as a file holds one.
fn probing(shape: ShapeBuilder, formula: &str) -> ShapeBuilder {
    shape.row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0")
}

/// Every formula worked out, as a file that was just opened and recalculated.
fn works(doc: &mut Document) {
    commit(doc, &Budget::default(), EvalOptions::default());
}

/// An edit made as `sheet.set_cell` makes one: the cell of the shape at place `at` is given the formula `text`, and the commit answers what the comparison with the document before
/// finds changed.
fn edit(doc: &mut Document, at: usize, addr: &CellAddr, text: &str) {
    let before = doc.clone();
    doc.write_cell(&sheet(at), addr, CellEdit::Formula { formula: Arc::new(parse(text)), value: None }, WriteOrigin::Automation).expect("a write");
    let changes = changes_between(&before, doc, 1);
    commit_changed(doc, &Budget::default(), EvalOptions::default(), 1, &changes);
}

/// The text the cell of the shape at place `at` holds.
fn text(doc: &Document, at: usize, addr: &CellAddr) -> String {
    let shape = doc.shape(&ShapeRef::top(Owner::Page(1), u32::try_from(at).unwrap())).expect("the shape");
    match shape.sheet.lookup(addr) {
        Lookup::Found(cell) => cell.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default(),
        other => panic!("{addr:?}: {other:?}"),
    }
}

/// The number the cell of the shape at place `at` holds.
fn number(doc: &Document, at: usize, addr: &CellAddr) -> f64 {
    text(doc, at, addr).parse().expect("a number")
}

#[test]
fn a_reader_of_a_name_with_spaces_follows_the_shape_when_it_is_resized_or_moved() {
    let disc = ShapeBuilder::new(3).named("Big disc", "Big disc").cell("Width", "3").cell("PinX", "2");
    let reader = probing(ShapeBuilder::new(4), "Big disc!Width*2+Big disc!PinX");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(disc).shape(reader)).build();
    works(&mut doc);
    assert_eq!(number(&doc, 1, &user("Probe")), 8.0);
    edit(&mut doc, 0, &direct("Width"), "5");
    assert_eq!(number(&doc, 1, &user("Probe")), 12.0, "resized");
    edit(&mut doc, 0, &direct("PinX"), "7");
    assert_eq!(number(&doc, 1, &user("Probe")), 17.0, "moved");
}

#[test]
fn a_formula_typed_with_a_name_with_spaces_is_worked_out_and_follows_the_shape() {
    let disc = ShapeBuilder::new(8).named("Big disc", "Big disc").cell("Width", "3");
    let reader = probing(ShapeBuilder::new(9), "0");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(disc).shape(reader)).build();
    works(&mut doc);
    edit(&mut doc, 1, &user("Probe"), "Big disc!Width+'Big disc'!Width");
    assert_eq!(number(&doc, 1, &user("Probe")), 6.0);
    edit(&mut doc, 0, &direct("Width"), "4");
    assert_eq!(number(&doc, 1, &user("Probe")), 8.0);
}

#[test]
fn a_reader_of_a_shape_with_no_name_follows_it_when_it_is_resized_or_moved() {
    let master = MasterBuilder::new().named("Scheibe", "Disc").shape(ShapeBuilder::new(1));
    let disc = ShapeBuilder::new(7).master(2).cell("Width", "7").cell("PinX", "1");
    let reader = probing(ShapeBuilder::new(12), "Disc.7!Width+Disc.7!PinX");
    let mut doc = DocBuilder::new().master(2, master).page(1, PageBuilder::new().shape(disc).shape(reader)).build();
    works(&mut doc);
    assert_eq!(number(&doc, 1, &user("Probe")), 8.0);
    edit(&mut doc, 0, &direct("PinX"), "4");
    assert_eq!(number(&doc, 1, &user("Probe")), 11.0, "moved");
    edit(&mut doc, 0, &direct("Width"), "9");
    assert_eq!(number(&doc, 1, &user("Probe")), 13.0, "resized");
}

/// A shape 4 inches wide with two `Control` rows under the keys given, `X` a share of the width, and a probe with `formula`.
fn controlled(first: &RowKey, second: &RowKey, formula: &str) -> ShapeBuilder {
    probing(
        ShapeBuilder::new(1).cell("Width", "4").row_formula("Control", None, first.clone(), "X", "Width*0.25", "0").row_formula(
            "Control",
            None,
            second.clone(),
            "X",
            "Width*0.5",
            "0",
        ),
        formula,
    )
}

#[test]
fn a_reader_of_a_rows_number_follows_the_shape_when_it_is_resized_and_when_the_row_is_edited() {
    for (first, second) in [(RowKey::Ix(0), RowKey::Ix(1)), (RowKey::name("p"), RowKey::name("q"))] {
        let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(controlled(&first, &second, "Controls.X2+Controls.X1"))).build();
        works(&mut doc);
        assert_eq!(number(&doc, 0, &user("Probe")), 3.0, "{first:?}");
        edit(&mut doc, 0, &direct("Width"), "8");
        assert_eq!(number(&doc, 0, &user("Probe")), 6.0, "{first:?}, resized");
        edit(&mut doc, 0, &CellAddr::in_row("Control", None, second.clone(), "X"), "10");
        assert_eq!(number(&doc, 0, &user("Probe")), 12.0, "{first:?}, the row's own cell edited");
        edit(&mut doc, 0, &CellAddr::in_row("Control", None, first.clone(), "X"), "1");
        assert_eq!(number(&doc, 0, &user("Probe")), 11.0, "{first:?}, the first row edited");
    }
}

#[test]
fn a_reader_on_another_shape_follows_a_row_it_reads_by_number() {
    for (first, second) in [(RowKey::Ix(0), RowKey::Ix(1)), (RowKey::name("p"), RowKey::name("q"))] {
        let rows = controlled(&first, &second, "0");
        let reader = probing(ShapeBuilder::new(2), "Sheet.1!Controls.X2");
        let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(rows).shape(reader)).build();
        works(&mut doc);
        assert_eq!(number(&doc, 1, &user("Probe")), 2.0, "{first:?}");
        edit(&mut doc, 0, &direct("Width"), "12");
        assert_eq!(number(&doc, 1, &user("Probe")), 6.0, "{first:?}, resized");
    }
}

#[test]
fn a_reader_of_a_rows_cell_by_its_bracketed_number_follows_the_cell() {
    let shape = probing(
        ShapeBuilder::new(1)
            .row_cell("Control", None, RowKey::Ix(0), "XDyn", "0.1")
            .row_cell("Control", None, RowKey::Ix(1), "XDyn", "0.2")
            .row_cell("Actions", None, RowKey::name("m"), "Menu", "first")
            .row_cell("Actions", None, RowKey::name("k"), "Menu", "second"),
        "Controls.XDyn[2]",
    )
    .row_formula("User", None, RowKey::name("Probe2"), "Value", "Actions.Menu[2]", "0");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    works(&mut doc);
    assert!((number(&doc, 0, &user("Probe")) - 0.2).abs() < 1e-9);
    assert_eq!(text(&doc, 0, &user("Probe2")), "second");
    edit(&mut doc, 0, &CellAddr::in_row("Control", None, RowKey::Ix(1), "XDyn"), "0.5");
    assert!((number(&doc, 0, &user("Probe")) - 0.5).abs() < 1e-9);
    edit(&mut doc, 0, &CellAddr::in_row("Actions", None, RowKey::name("k"), "Menu"), "\"third\"");
    assert_eq!(text(&doc, 0, &user("Probe2")), "third");
}
