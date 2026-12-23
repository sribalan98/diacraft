use diacraft_doc::{Cell as DocCell, CellName, Page, RowKey};

use super::*;
use crate::tally::core;

/// A shape that holds a scheme cell of its own, a number the page does not select, and a lock.
fn shape_with_own_cells(id: u32) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    let mut sheet = diacraft_doc::Sheet::default();
    for (name, value) in [("ColorSchemeIndex", "40"), ("LockThemeFonts", "0")] {
        sheet.cells.insert(CellName::new(name), DocCell::constant(Value::from_text(value)));
    }
    shape.sheet = Arc::new(sheet);
    shape
}

#[test]
fn the_locks_of_a_page_are_found_through_one_resolver_whatever_the_shapes() {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec((1..=2_000).map(|id| Arc::new(shape_with_own_cells(id))).collect());
    doc.pages.push(Arc::new(page));
    core::reset();
    let plan = plan_page(&doc, 1, [1001, 1001, 1001, 1001, 1001, 0, 0], None, EVERY_SELECTOR, None, &REMOVED_CELLS).unwrap().plan;
    assert_eq!(plan.len(), 2_000, "every shape has a number of its own to change");
    assert_eq!(core::resolvers_made(), 1, "one resolver for the page, and not one for each shape");
}

#[test]
fn a_page_with_no_shape_that_has_a_number_of_its_own_makes_no_resolver() {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec((1..=100).map(|id| Arc::new(Shape::new(id))).collect());
    doc.pages.push(Arc::new(page));
    core::reset();
    plan_page(&doc, 1, [0; 7], Some(1), EVERY_SELECTOR, None, &REMOVED_CELLS).unwrap();
    assert_eq!(core::resolvers_made(), 0);
}

/// A shape with a colour scheme number of its own that its theme lock keeps, on layer 0.
fn shape_kept_by_theme_lock(id: u32) -> Shape {
    let mut shape = shape_with_own_cells(id);
    let mut sheet = (*shape.sheet).clone();
    for (name, value) in [("LayerMember", "0"), ("LockThemeColors", "1")] {
        sheet.cells.insert(CellName::new(name), DocCell::constant(Value::from_text(value)));
    }
    shape.sheet = Arc::new(sheet);
    shape
}

#[test]
fn a_shape_a_theme_lock_keeps_on_a_locked_layer_counts_as_locked_alone() {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    let mut sheet = (*page.sheet).clone();
    sheet.set_cell(&CellAddr::in_row("Layer", None, RowKey::Ix(0), "Lock"), DocCell::constant(Value::from_text("1"))).unwrap();
    page.sheet = Arc::new(sheet);
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape_kept_by_theme_lock(1))]);
    doc.pages.push(Arc::new(page));
    let plan = plan_page(&doc, 1, [1001, 1001, 1001, 1001, 1001, 0, 0], None, EVERY_SELECTOR, None, &REMOVED_CELLS).unwrap();
    assert_eq!((plan.locked, plan.theme_locked), (1, 0), "a shape on a locked layer counts as locked, whatever a theme lock keeps");
}

#[test]
fn a_shape_a_theme_lock_keeps_on_a_free_layer_counts_as_theme_locked() {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape_kept_by_theme_lock(1))]);
    doc.pages.push(Arc::new(page));
    let plan = plan_page(&doc, 1, [1001, 1001, 1001, 1001, 1001, 0, 0], None, EVERY_SELECTOR, None, &REMOVED_CELLS).unwrap();
    assert_eq!((plan.locked, plan.theme_locked), (0, 1), "a shape on a free layer that a theme lock keeps counts as theme-locked");
}
