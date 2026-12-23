//! What the largest page of a drawing is said to have, beside what the file that is written has.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Document, Master, Page, Row, Section, Shape, ShapeType, Value};

use super::largest_part;
use crate::limits::Limits;
use crate::read::read;
use crate::write::write;

/// A line of `rows` rows of two cells each, a group of it when `grouped`.
fn a_line(id: u32, rows: u32, grouped: bool) -> Shape {
    let mut path = Section::new("Geometry", Some(0));
    for ix in 1..=rows {
        let kind = if ix == 1 { "MoveTo" } else { "LineTo" };
        let at = |n: u32| Cell::constant(Value::from_text(&n.to_string())).with_unit("IN");
        path.append_row(Row::indexed(ix, Some(kind), vec![("X", at(ix)), ("Y", at(1))]));
    }
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text("1")));
    sheet.sections.push(Arc::new(path));
    if !grouped {
        return shape;
    }
    let mut group = Shape::new(id + 1);
    group.kind = ShapeType::Group;
    group.children = std::iter::once(Arc::new(shape)).collect();
    group
}

#[test]
fn the_largest_page_is_said_to_have_what_the_file_has_of_it_and_a_few_items_more_at_the_most() {
    let mut doc = Document::new_blank();
    let mut small = Page::new(1, "Small");
    small.shapes = std::iter::once(Arc::new(a_line(1, 3, false))).collect();
    let mut large = Page::new(2, "Large");
    large.shapes = vec![Arc::new(a_line(1, 400, false)), Arc::new(a_line(2, 200, true))].into_iter().collect();
    large.connects = std::iter::once(Connect { from_sheet: 1, to_sheet: 2, ..Connect::default() }).collect();
    doc.pages = [small, large].into_iter().map(Arc::new).collect();
    let (items, bytes) = largest_part(&doc).expect("small pages");
    let file = write(&doc, None).unwrap();
    let stats = read(&file, &Limits::default()).unwrap().1.stats;
    let of_the_file = stats.max_xml_items as u64;
    assert!((of_the_file..=of_the_file + 16).contains(&items), "{items} said, and the file has {of_the_file}");
    assert!(bytes > items, "{bytes} bytes");
}

#[test]
fn a_master_counts_as_a_page_does() {
    let mut doc = Document::new_blank();
    let of_the_page = largest_part(&doc).unwrap();
    let shapes = std::iter::once(Arc::new(a_line(1, 100, false))).collect();
    doc.masters = std::iter::once(Arc::new(Master { id: 1, shapes, ..Master::default() })).collect();
    assert!(largest_part(&doc).unwrap().0 > of_the_page.0 + 1_000);
}

#[test]
fn a_page_of_more_than_a_part_may_have_is_too_large_though_its_shapes_share_one_sheet() {
    let mut doc = Document::new_blank();
    let line = a_line(1, 2_000, false);
    let mut page = Page::new(1, "Page");
    // Each shape is 22,000 items and more, of the 6,000,000 a part may have.
    page.shapes = (1..=300)
        .map(|id| {
            let mut one = line.clone();
            one.id = id;
            Arc::new(one)
        })
        .collect();
    doc.pages = std::iter::once(Arc::new(page)).collect();
    assert_eq!(largest_part(&doc), None);
}
