use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Sheet, Value};
use diacraft_testkit::fixtures::blank_document;

use super::*;

/// A page with one shape whose `Relationships` names `lists` lists under code 5, and its `Height`.
fn item_that_names(lists: u32, height: f64) -> Document {
    let mut doc = blank_document();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shape = Shape::new(1);
    shape.kind = ShapeType::Shape;
    let named: String = (0..lists).map(|n| format!(",Sheet.{}!SheetRef()", 100 + n)).collect();
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("Relationships"), Cell::with_formula(&format!("SUM(DEPENDSON(5{named}))"), Some(Value::from_text("0"))));
    sheet.cells.insert(CellName::new("Height"), Cell::constant(Value::from_text(&height.to_string())).with_unit("IN"));
    shape.sheet = Arc::new(sheet);
    page.shapes.push(Arc::new(shape));
    doc
}

#[test]
fn a_middle_takes_the_place_before_the_first_that_lies_after_it_along_the_way() {
    let middles = [Some((0.0, 3.0)), None, Some((0.0, 2.0)), Some((0.0, 1.0))];
    // Top to bottom (the page's y is up): after the first, before the third.
    assert_eq!(first_after(Way::Down, &middles, (0.0, 2.5)), 2);
    assert_eq!(first_after(Way::Down, &middles, (0.0, 4.0)), 0);
    assert_eq!(first_after(Way::Down, &middles, (0.0, 0.0)), 4);
    assert_eq!(first_after(Way::Up, &middles, (0.0, 0.0)), 0);
    let across = [Some((1.0, 0.0)), Some((2.0, 0.0))];
    assert_eq!(first_after(Way::Right, &across, (1.5, 0.0)), 1);
    assert_eq!(first_after(Way::Left, &across, (1.5, 0.0)), 0);
    assert_eq!(first_after(Way::Down, &[], (0.0, 0.0)), 0);
}

#[test]
fn a_place_counted_from_one_is_the_nearest_valid_index() {
    assert_eq!([0, 1, 2, 3, 4, usize::MAX].map(|at| index_of_place(at, 2)), [0, 0, 1, 2, 2, 2]);
    assert_eq!(index_of_place(5, 0), 0);
}

/// One item that names thousands of lists: the step after an edit collects no more than the cap of an edit's lists.
#[test]
fn a_shape_that_names_thousands_of_lists_gives_the_step_after_an_edit_no_more_than_its_cap() {
    let before = item_that_names(2_000, 1.0);
    let after = item_that_names(2_000, 2.0);
    let found = changed_lists(&before, &after, 1).unwrap();
    assert_eq!(found.len(), MAX_FOLLOWED);
}
