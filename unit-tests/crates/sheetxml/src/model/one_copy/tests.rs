use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Page, Row, Section, Shape, ShapeList, Sheet, Style, Text, TextPart, Value};

use super::hold_once;
use crate::model::held_bytes_of;

/// A cell that holds `text`.
fn cell(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A shape as a reader makes one: its cells keep the order they were read in, and each value depends on `id`, so that no two shapes are equal.
fn read_shape(id: u32) -> Shape {
    let mut sheet = Sheet::default();
    for name in ["Width", "PinX", "Height"] {
        sheet.cells.insert_read(CellName::new(name), cell(&format!("{id}.{}", name.len())));
    }
    for ix in 0..2 {
        let mut section = Section::new("Geometry", Some(ix));
        section.cells.insert_read(CellName::new("NoFill"), cell("0"));
        section.append_row(Row::indexed(1, Some("MoveTo"), vec![("X", cell(&format!("{id}"))), ("Y", cell("0"))]));
        sheet.sections.push(Arc::new(section));
    }
    let mut shape = Shape::new(id);
    shape.sheet = Arc::new(sheet);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(format!("Label {id}")))], ..Text::default() }));
    shape
}

/// A drawing of two pages, a master and a style sheet, whose second page has a group. Every call makes allocations of its own, as two reads of one file do.
fn read_drawing() -> Document {
    let mut doc = Document::empty();
    let mut style = Style { id: 0, name: Some(Arc::from("No Style")), ..Style::default() };
    Arc::make_mut(&mut style.sheet).cells.insert_read(CellName::new("LineWeight"), cell("0.01"));
    doc.styles.push(Arc::new(style));
    let mut master = Master { id: 4, name: Some(Arc::from("Box")), ..Master::default() };
    master.shapes = ShapeList::from_vec(vec![Arc::new(read_shape(5))]);
    doc.masters.push(Arc::new(master));
    let mut first = Page::new(1, "First");
    first.shapes = (1..=300).map(|id| Arc::new(read_shape(id))).collect();
    doc.pages.push(Arc::new(first));
    let mut second = Page::new(2, "Second");
    let mut group = read_shape(10);
    group.children = ShapeList::from_vec(vec![Arc::new(read_shape(11)), Arc::new(read_shape(12))]);
    second.shapes = ShapeList::from_vec(vec![Arc::new(group), Arc::new(read_shape(13))]);
    doc.pages.push(Arc::new(second));
    doc
}

/// What the two hold between them beyond what `drawing` holds alone, in bytes.
fn beside(read: &Document, drawing: &Document) -> u64 {
    held_bytes_of([drawing, read], u64::MAX).saturating_sub(held_bytes_of([drawing], u64::MAX))
}

/// The shape with this `ID` on the page at `page`, at the top.
fn shape_on(doc: &Document, page: usize, id: u32) -> &Arc<Shape> {
    doc.pages.get(page).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap()
}

/// Edits the shape at `at` of the page at `page`.
fn edit(doc: &mut Document, page: usize, at: usize, f: impl FnOnce(&mut Shape)) {
    f(Arc::make_mut(Arc::make_mut(doc.pages.get_mut(page).unwrap()).shapes.get_mut(at).unwrap()));
}

#[test]
fn a_model_that_reads_as_the_drawing_holds_the_drawings_own_pages_masters_and_styles() {
    let drawing = read_drawing();
    let mut read = read_drawing();
    assert!(beside(&read, &drawing) > held_bytes_of([&drawing], u64::MAX) / 2, "two reads hold two models");
    hold_once(&mut read, &drawing);
    assert!(read.pages.is_same_list_as(&drawing.pages), "the pages are the drawing's own list");
    assert!(read.masters.is_same_list_as(&drawing.masters));
    assert!(read.styles.is_same_list_as(&drawing.styles));
    assert!(Arc::ptr_eq(&read.sheet, &drawing.sheet));
    let own = beside(&read, &drawing);
    assert!(own < 4_096, "a drawing and the model that shares it are held once: {own} bytes more");
}

#[test]
fn a_shape_that_differs_is_the_models_own_and_everything_else_is_the_drawings() {
    let drawing = read_drawing();
    let edited = || {
        let mut read = read_drawing();
        edit(&mut read, 0, 7, |shape| {
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), cell("99"));
        });
        read
    };
    let (mut read, as_read) = (edited(), edited());
    hold_once(&mut read, &drawing);
    assert_eq!(read, as_read, "the model says what it said");
    let (own, held) = (shape_on(&read, 0, 8), shape_on(&drawing, 0, 8));
    assert_eq!(own.sheet.cell("PinX").and_then(|c| c.value.as_ref()).map(Value::text), Some("99"));
    assert!(!Arc::ptr_eq(own, held) && !Arc::ptr_eq(&own.sheet, &held.sheet));
    assert!(own.sheet.sections.iter().zip(&held.sheet.sections).all(|(a, b)| Arc::ptr_eq(a, b)), "the sections of its sheet are the drawing's");
    assert!(own.text.as_ref().zip(held.text.as_ref()).is_some_and(|(a, b)| Arc::ptr_eq(a, b)), "and so is its text");
    let shared = read.pages.get(0).unwrap().shapes.iter().zip(drawing.pages.get(0).unwrap().shapes.iter()).filter(|(a, b)| Arc::ptr_eq(a, b)).count();
    assert_eq!(shared, 299, "every other shape of the page is the drawing's");
    assert!(Arc::ptr_eq(read.pages.get(1).unwrap(), drawing.pages.get(1).unwrap()), "and so is the other page");
}

#[test]
fn a_member_of_a_group_that_differs_leaves_the_other_members_the_drawings() {
    let drawing = read_drawing();
    let edited = || {
        let mut read = read_drawing();
        edit(&mut read, 1, 0, |group| {
            Arc::make_mut(group.children.get_mut(1).unwrap()).name = Some(Arc::from("Another"));
        });
        read
    };
    let (mut read, as_read) = (edited(), edited());
    hold_once(&mut read, &drawing);
    assert_eq!(read, as_read);
    let (own, held) = (shape_on(&read, 1, 10), shape_on(&drawing, 1, 10));
    assert!(!Arc::ptr_eq(own, held), "the group holds a member that differs");
    assert!(Arc::ptr_eq(&own.sheet, &held.sheet));
    assert!(Arc::ptr_eq(own.children.get(0).unwrap(), held.children.get(0).unwrap()));
    assert!(!Arc::ptr_eq(own.children.get(1).unwrap(), held.children.get(1).unwrap()));
    assert!(Arc::ptr_eq(shape_on(&read, 1, 13), shape_on(&drawing, 1, 13)));
}

#[test]
fn shapes_that_stand_in_other_places_are_shared_by_their_ids() {
    let drawing = read_drawing();
    let edited = || {
        let mut read = read_drawing();
        let page = Arc::make_mut(read.pages.get_mut(0).unwrap());
        page.shapes.remove(0);
        page.shapes.push(Arc::new(read_shape(900)));
        read
    };
    let (mut read, as_read) = (edited(), edited());
    hold_once(&mut read, &drawing);
    assert_eq!(read, as_read, "the order of the model stands");
    let page = read.pages.get(0).unwrap();
    assert!(page.shapes.iter().filter(|shape| shape.id != 900).all(|shape| Arc::ptr_eq(shape, shape_on(&drawing, 0, shape.id))));
}

#[test]
fn a_sheet_whose_cells_were_read_in_another_order_is_not_the_drawings() {
    // Two such sheets are equal to `==`, and a writer writes them in two orders.
    let drawing = read_drawing();
    let mut read = read_drawing();
    edit(&mut read, 0, 3, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let cells: Vec<_> = sheet.cells.iter().map(|(name, cell)| (name.clone(), cell.clone())).collect();
        sheet.cells = diacraft_doc::Cells::new();
        for (name, cell) in cells {
            sheet.cells.insert_read(name, cell);
        }
    });
    let (own, held) = (shape_on(&read, 0, 4), shape_on(&drawing, 0, 4));
    assert!(own == held && !own.sheet.cells.same_read_order(&held.sheet.cells), "the two are equal and in two orders");
    let order: Vec<String> = own.sheet.cells.written(diacraft_doc::CellPlace::Sheet).iter().map(|(name, _)| name.as_str().to_owned()).collect();
    hold_once(&mut read, &drawing);
    let after = shape_on(&read, 0, 4);
    assert!(!Arc::ptr_eq(&after.sheet, &shape_on(&drawing, 0, 4).sheet));
    let kept: Vec<String> = after.sheet.cells.written(diacraft_doc::CellPlace::Sheet).iter().map(|(name, _)| name.as_str().to_owned()).collect();
    assert_eq!(kept, order, "the model keeps the order of its file");
}

#[test]
fn a_shape_made_here_is_shared_with_the_model_of_the_file_it_was_written_to() {
    // The cells of a shape made here hold no order they were read in; the file it is written to has them in the order a writer gives them, and the model of it says that order.
    let mut drawing = read_drawing();
    let mut made = Shape::new(500);
    for name in ["Width", "PinX", "FillForegnd"] {
        Arc::make_mut(&mut made.sheet).cells.put(name, cell("1"));
    }
    let mut as_file = Shape::new(500);
    for (name, value) in made.sheet.cells.written(diacraft_doc::CellPlace::Sheet) {
        Arc::make_mut(&mut as_file.sheet).cells.insert_read(name.clone(), value.clone());
    }
    let mut read = read_drawing();
    Arc::make_mut(drawing.pages.get_mut(1).unwrap()).shapes.push(Arc::new(made));
    Arc::make_mut(read.pages.get_mut(1).unwrap()).shapes.push(Arc::new(as_file));
    hold_once(&mut read, &drawing);
    assert!(Arc::ptr_eq(shape_on(&read, 1, 500), shape_on(&drawing, 1, 500)));
    assert!(read.pages.is_same_list_as(&drawing.pages));
}
