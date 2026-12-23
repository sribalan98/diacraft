use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Page, Shape, ShapeList, Value};

use super::held_by_part;
use crate::model::held_bytes_of;

/// `count` shapes, each with a sheet of its own.
fn shapes(count: u32) -> ShapeList {
    (1..=count)
        .map(|id| {
            let mut shape = Shape::new(id);
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text(&format!("{id}.5"))));
            Arc::new(shape)
        })
        .collect()
}

#[test]
fn a_drawing_is_counted_whole_and_by_its_largest_page_in_one_walk() {
    let mut doc = Document::empty();
    for (id, count) in [(1, 100), (2, 300), (3, 50)] {
        let mut page = Page::new(id, "Page");
        page.shapes = shapes(count);
        doc.pages.push(Arc::new(page));
    }
    let mut master = Master { id: 1, ..Master::default() };
    master.shapes = shapes(10);
    doc.masters.push(Arc::new(master));
    let whole = held_bytes_of([&doc], u64::MAX);
    let held = held_by_part(&doc);
    // (The heads of the pages are counted once more: a copy of each is what the walk of the shapes stands on.)
    assert!(held.whole >= whole && held.whole < whole + 8_192, "{held:?}, {whole} whole");
    let shapes = held.whole - held.but_shapes;
    assert!(held.largest > shapes / 2 && held.largest < shapes * 3 / 4, "300 of the 460 shapes are on one page: {held:?}");
}

#[test]
fn a_page_that_holds_the_shapes_of_another_adds_nothing_to_it() {
    let mut doc = Document::empty();
    let list = shapes(200);
    for id in 1..=3 {
        let mut page = Page::new(id, "Page");
        page.shapes = list.clone();
        doc.pages.push(Arc::new(page));
    }
    let held = held_by_part(&doc);
    assert!(held.whole - held.but_shapes < held.largest + 4_096, "the three pages hold one list: {held:?}");
}
