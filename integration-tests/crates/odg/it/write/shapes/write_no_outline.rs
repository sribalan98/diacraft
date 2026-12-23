//! A shape that shows no `Geometry` section: it is written as a frame that is neither filled nor stroked, with its words.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Shape, Sheet, Style, Text, TextPart, Value};
use diacraft_odg::SaveNote;

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, open, open_bytes, part, real};
use crate::write::shapes::write_new::{push_shape, rectangle};

/// A rectangle's frame, fill and line, with words and with no `Geometry` section.
fn words_alone(id: u32) -> Shape {
    let mut shape = rectangle(id, "Words.1", (2.0, 3.0, 4.0, 2.0));
    Arc::make_mut(&mut shape.sheet).sections.retain(|s| s.name.as_str() != "Geometry");
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("only words"))], ..Text::default() }));
    shape
}

#[test]
fn a_shape_with_words_and_no_geometry_is_written_as_a_frame_with_no_fill_and_no_line() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, words_alone(id));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let content = part(&saved.bytes, "content.xml");
    let element = content.split("draw:name=\"Words.1\"").nth(1).unwrap().split("</draw:custom-shape>").next().unwrap();
    assert!(element.contains("only words"), "{element}");
    assert!(element.contains(" F S N\""), "the path says it is neither filled nor stroked: {element}");
    assert!(!saved.notes.iter().any(|n| matches!(n, SaveNote::OutlineApproximated { .. })), "{:?}", saved.notes);
    let back = open_bytes(saved.bytes);
    let read = back.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name.as_deref() == Some("Words.1")).unwrap();
    assert!(read.sheet.sections.iter().all(|s| s.name.as_str() != "Geometry"), "{:?}", read.sheet.sections);
}

/// A shape that takes its fill and its line from its style sheet and shows no `Geometry` section is written the same way: the path says it is neither filled nor stroked.
#[test]
fn a_shape_with_no_geometry_takes_no_fill_and_no_line_from_its_style() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    let style = u32::try_from(o.doc.styles.len()).unwrap();
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, value) in [("FillPattern", "1"), ("FillForegnd", "#993300"), ("LinePattern", "1"), ("LineColor", "#000000")] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    let name: Option<Arc<str>> = Some(Arc::from("Filled"));
    o.doc.styles.push(Arc::new(Style { id: style, name: name.clone(), name_u: name, sheet: Arc::new(sheet), ..Style::default() }));
    let mut shape = words_alone(id);
    let own = Arc::make_mut(&mut shape.sheet);
    for name in ["FillPattern", "FillForegnd", "LinePattern"] {
        own.cells.remove(name);
    }
    own.links = Links { line: Some(style), fill: Some(style), text: Some(style) };
    push_shape(&mut o.doc, shape);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let content = part(&saved.bytes, "content.xml");
    let element = content.split("draw:name=\"Words.1\"").nth(1).unwrap().split("</draw:custom-shape>").next().unwrap();
    assert!(element.contains(" F S N\""), "the path says it is neither filled nor stroked: {element}");
    assert!(!saved.notes.iter().any(|n| matches!(n, SaveNote::OutlineApproximated { .. })), "{:?}", saved.notes);
}

/// A shape that has a `Geometry` section no path says (a row of a type whose cell is missing) still gets the rectangle in its place, and the save says so.
#[test]
fn a_shape_whose_sections_cannot_be_written_keeps_the_rectangle_and_the_note() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "Words.1", (2.0, 3.0, 4.0, 2.0));
    let section = Arc::make_mut(&mut shape.sheet).sections.iter_mut().find(|s| s.name.as_str() == "Geometry").unwrap();
    // A `PolylineTo` row with no `A` cell says no vertices.
    Arc::make_mut(&mut Arc::make_mut(section).rows[1]).row_type = Some("PolylineTo".into());
    push_shape(&mut o.doc, shape);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let content = part(&saved.bytes, "content.xml");
    let element = content.split("draw:name=\"Words.1\"").nth(1).unwrap().split("</draw:custom-shape>").next().unwrap();
    assert!(element.contains("\"M 0 0 L 21600 0 21600 21600 0 21600 Z N\""), "the rectangle stands for the outline: {element}");
    assert!(saved.notes.iter().any(|n| matches!(n, SaveNote::OutlineApproximated { .. })), "{:?}", saved.notes);
}
