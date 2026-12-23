use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, Sheet, Value};
use diacraft_testkit::fixtures::blank_document;

use super::*;

/// A document whose first page holds `n` rectangles side by side.
fn page_of(n: u32) -> Document {
    let mut doc = blank_document();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for id in 1..=n {
        let mut shape = Shape::new(id);
        shape.kind = ShapeType::Shape;
        let mut sheet = Sheet::default();
        for (name, v) in
            [("PinX", f64::from(id)), ("PinY", 1.0), ("Width", 0.5), ("Height", 0.5), ("LocPinX", 0.25), ("LocPinY", 0.25), ("Angle", 0.0)]
        {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&v.to_string())).with_unit("IN"));
        }
        shape.sheet = Arc::new(sheet);
        page.shapes.push(Arc::new(shape));
    }
    doc
}

#[test]
fn a_spent_budget_is_an_error_and_never_no_box() {
    let doc = page_of(3);
    let _edit = EditWork::enter_with(200);
    let page = Page::read(&doc, 1).unwrap();
    // A read of the page costs a step for each shape: the rest is spent on measuring.
    let mut asked = 0;
    loop {
        match page.bounds(2) {
            Ok(Some(_)) => asked += 1,
            Ok(None) => panic!("a spent budget was read as no box after {asked} boxes"),
            Err(e) => {
                assert!(e.message.contains("steps of work in one command"), "{}", e.message);
                break;
            }
        }
        assert!(asked < 100, "the budget never ran out");
    }
    assert!(page.bounds(2).is_err(), "and it stays spent");
    assert_eq!(page.work.left(), 0);
}

#[test]
fn the_reads_of_one_edit_share_one_budget_and_a_read_outside_an_edit_has_its_own() {
    let doc = page_of(10);
    {
        let _edit = EditWork::enter_with(25);
        Page::read(&doc, 1).unwrap();
        Page::read(&doc, 1).unwrap();
        let e = Page::read(&doc, 1).err().expect("the third read of ten shapes is more than 25 steps");
        assert!(e.message.contains("steps of work in one command"), "{}", e.message);
    }
    Page::read(&doc, 1).unwrap();
    Page::read(&doc, 1).unwrap();
}

#[test]
fn a_shape_asked_about_is_one_probe_of_a_set_and_not_a_search_of_the_list() {
    let mut list = Unique::new();
    crate::tally::draw::reset();
    for round in 0..3_u32 {
        for id in 0..20_000_u32 {
            list.push(id + round);
        }
    }
    assert_eq!(list.len(), 20_002);
    assert!(list.contains(20_001));
    assert_eq!(crate::tally::draw::unique_probes(), 60_000, "one step for each shape asked about, however long the list");
}

/// A box whose sides are past half the largest number has its middle in it (the sum of two sides can overflow to an infinity), so a shape there is in a container
/// and a member's edge is not moved by an infinity.
#[test]
fn a_box_at_the_far_end_of_the_numbers_holds_its_own_middle() {
    for (lo, hi) in [(f64::MAX, f64::MAX), (f64::MAX / 2.0 * 1.5, f64::MAX), (-f64::MAX, -f64::MAX), (-f64::MAX, f64::MAX), (1.0, 3.0)] {
        let r = Rect { x0: lo, y0: lo, x1: hi, y1: hi };
        let (cx, cy) = r.centre();
        assert!(cx.is_finite() && cy.is_finite() && r.contains((cx, cy)), "{lo} to {hi}: the middle {cx} is in the box");
    }
    assert_eq!(Rect { x0: 1.0, y0: -2.0, x1: 3.0, y1: 4.0 }.centre(), (2.0, 1.0), "a box of ordinary sides has its middle where it was");
}
