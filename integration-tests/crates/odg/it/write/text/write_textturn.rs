//! The standard turn of a new custom shape's text (`draw:text-rotate-angle`), and the turn of a shape of the file that the
//! model writer writes again.
//!
//! The model's `TxtAngle` is the text's own turn, in radians, beside the frame's flips. The file states it in degrees, and
//! LibreOffice turns the text half a turn more with `FlipY` and the other way round beside one mirror; the writer writes the
//! inverse, so that a read gives the session's turn back. A title dropped on a container's left strip is a narrow frame with
//! `TxtAngle` 90 degrees: the new-shape writer writes the half turn of `FlipY` and the inverse turn, so a reader that draws
//! the standard markup turns the word and does not stack the letters in a column.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, Text, TextPart, Value};
use diacraft_odg::{WriteOptions, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, num_of, open, open_bytes, part, real};
use crate::write::shapes::write_new::{push_shape, rectangle};

fn cell(value: f64, unit: Option<&str>) -> Cell {
    Cell::read(None, Some(&value.to_string()), unit, None, &mut 1_000)
}

fn put_number(shape: &mut Shape, name: &str, value: f64, unit: Option<&str>) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell(value, unit));
}

/// A centred text block whose horizontal layout width runs along a strip after a quarter turn.
fn strip_block(shape: &mut Shape) {
    let (w, h) = (num_of(shape, "Width"), num_of(shape, "Height"));
    for (name, value) in [("TxtWidth", h), ("TxtHeight", w), ("TxtPinX", w / 2.0), ("TxtPinY", h / 2.0)] {
        put_number(shape, name, value, Some("IN"));
    }
}

/// The turn of the text in degrees, as the model holds it in radians.
fn put_text_turn(shape: &mut Shape, degrees: f64) {
    put_number(shape, "TxtAngle", degrees.to_radians(), Some("RAD"));
}

fn with_text(mut shape: Shape, text: &str) -> Shape {
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() }));
    shape
}

fn text_of(content: &str) -> String {
    let start = content.rfind("<draw:custom-shape ").expect("a new custom shape");
    let end = content[start..].find("</draw:custom-shape>").expect("its end");
    content[start..start + end].to_owned()
}

fn geometry_of(element: &str) -> &str {
    let start = element.find("<draw:enhanced-geometry ").expect("its geometry");
    let end = start + element[start..].find("/>").expect("its end");
    &element[start..end]
}

fn one_turn(geometry: &str) -> Option<String> {
    let (name, at) = ("draw:text-rotate-angle=\"", geometry.find("draw:text-rotate-angle=\"")?);
    let rest = &geometry[at + name.len()..];
    Some(rest[..rest.find('"')?].to_owned())
}

/// A new custom shape whose text is turned is written with the standard `draw:text-rotate-angle` on its geometry, once, for
/// either sign; DiaCraft reads the turn back and a second save is no edit.
#[test]
fn a_new_shapes_text_turn_is_written_once_in_both_directions_and_reads_back() {
    for degrees in [90.0, -90.0] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let id = o.index.next_id(0).unwrap();
        let mut shape = with_text(rectangle(id, "Title", (2.0, 3.0, 1.0, 4.0)), "Intake");
        put_text_turn(&mut shape, degrees);
        strip_block(&mut shape);
        push_shape(&mut o.doc, shape);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("saved: {e}"));
        let content = part(&saved.bytes, "content.xml");
        let element = text_of(&content);
        let geometry = geometry_of(&element);
        assert_eq!(geometry.matches("draw:text-rotate-angle=").count(), 1, "{degrees}: one attribute, not two: {element}");
        let area = geometry.split("draw:text-areas=\"").nth(1).expect("the standard block for a 4 cm line");
        let coords: Vec<f64> = area.split('"').next().unwrap().split_whitespace().map(|v| v.parse().unwrap()).collect();
        assert_eq!(coords.len(), 4);
        for (got, want) in coords.iter().zip([-32400.0, 8100.0, 54000.0, 13500.0]) {
            assert!((got - want).abs() < 0.001, "{geometry}");
        }
        let want = format!("{degrees}");
        assert_eq!(one_turn(geometry).as_deref(), Some(want.as_str()), "{degrees}: {element}");
        let back = open_bytes(saved.bytes.clone());
        let read = back.doc.pages.get(0).unwrap().shapes.get(1).expect("the new shape reads back").clone();
        let turn = num_of(&read, "TxtAngle").to_degrees();
        assert!((turn - degrees).abs() < 1e-7, "{degrees}: read back {turn}");
        for (cell, want) in [("TxtWidth", 4.0), ("TxtHeight", 1.0), ("TxtPinX", 0.5), ("TxtPinY", 2.0)] {
            let got = num_of(&read, cell) / crate::support::drawing::cm(1.0);
            assert!((got - want).abs() < 1e-7, "{degrees}: {cell} is {got} cm, not {want}");
        }
        let chars: String =
            read.text.as_ref().unwrap().parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect();
        assert_eq!(chars, "Intake", "{degrees}: the text");
        let again = real(&o.doc, &saved.bytes, &saved.index).unwrap();
        assert!(!again.edited && again.bytes == saved.bytes, "{degrees}: a second save is no edit");
    }
}

/// A new shape with plain text and no turn writes no `draw:text-rotate-angle`, so a reader turns nothing.
#[test]
fn a_new_shapes_plain_text_has_no_text_turn_attribute() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, with_text(rectangle(id, "R", (2.0, 3.0, 4.0, 2.0)), "Plain"));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let element = text_of(&part(&saved.bytes, "content.xml"));
    assert_eq!(geometry_of(&element).matches("draw:text-rotate-angle=").count(), 0, "{element}");
    assert!(!geometry_of(&element).contains("draw:text-areas="), "{element}");
    let back = open_bytes(saved.bytes);
    let read = back.doc.pages.get(0).unwrap().shapes.get(1).expect("the new shape reads back").clone();
    assert!(read.sheet.cell("TxtAngle").is_none(), "no turn, no cell");
}

/// The flip control: `FlipY` is half a turn more in the file, so a shape with no text turn is written 180 (as before), and
/// one whose text is turned 90 degrees beside `FlipY` is written 90; both read back as the session has them.
#[test]
fn a_flipped_new_shape_keeps_the_turn_the_session_has() {
    for (flip_x, flip_y, degrees, file) in
        [(false, true, 0.0, "180"), (false, true, 90.0, "90"), (true, false, 90.0, "-90"), (true, true, 90.0, "-90"), (false, false, 0.0, "")]
    {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let id = o.index.next_id(0).unwrap();
        let mut shape = with_text(rectangle(id, "Title", (2.0, 3.0, 1.0, 4.0)), "Intake");
        strip_block(&mut shape);
        if flip_x {
            put_number(&mut shape, "FlipX", 1.0, None);
        }
        if flip_y {
            put_number(&mut shape, "FlipY", 1.0, None);
        }
        if degrees != 0.0 {
            put_text_turn(&mut shape, degrees);
        }
        push_shape(&mut o.doc, shape);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("saved: {e}"));
        let element = text_of(&part(&saved.bytes, "content.xml"));
        let geometry = geometry_of(&element);
        assert_eq!(geometry.contains("draw:text-areas="), degrees != 0.0, "{element}");
        assert_eq!(geometry.matches("draw:text-rotate-angle=").count(), usize::from(!file.is_empty()), "{element}");
        assert_eq!(one_turn(geometry).as_deref(), (!file.is_empty()).then_some(file), "{element}");
        let back = open_bytes(saved.bytes);
        let read = back.doc.pages.get(0).unwrap().shapes.get(1).expect("the new shape reads back").clone();
        assert_eq!(num_of(&read, "FlipY"), f64::from(flip_y), "the flip");
        let turn = num_of(&read, "TxtAngle").to_degrees();
        assert!((turn - degrees).abs() < 1e-7, "{degrees}: read back {turn}");
    }
}

/// The markup path of a shape of the file is unchanged: its held geometry says its text turn once, as it was read, and a
/// change of `TxtAngle` in the session is written once and read back.
#[test]
fn a_held_shapes_text_turn_is_written_once_and_follows_the_session() {
    let shape = r#"<draw:custom-shape draw:name="t" svg:x="1cm" svg:y="3cm" svg:width="1cm" svg:height="4cm"><text:p>Intake</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:text-rotate-angle="30"/></draw:custom-shape>"#;
    let o = open(&Drawing::a4().page(shape));
    let read = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    assert!((num_of(&read, "TxtAngle").to_degrees() - 30.0).abs() < 1e-9, "the held turn");
    // The model writer (a save as a new file) writes the held element with the turn it holds, once.
    let same = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("saved: {e}"));
    let element = text_of(&part(&same.bytes, "content.xml"));
    let geometry = geometry_of(&element);
    assert_eq!(geometry.matches("draw:text-rotate-angle=").count(), 1, "{element}");
    assert_eq!(one_turn(geometry).as_deref(), Some("30"), "{element}");
    // A change of the session's turn is written once and reads back.
    let mut changed = o.doc.clone();
    let target = crate::write::plan::write_core::shape_mut(&mut changed, 0, read.id);
    put_text_turn(target, -90.0);
    let saved = write_with(&changed, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("saved: {e}"));
    let element = text_of(&part(&saved.bytes, "content.xml"));
    let geometry = geometry_of(&element);
    assert_eq!(geometry.matches("draw:text-rotate-angle=").count(), 1, "{element}");
    assert_eq!(one_turn(geometry).as_deref(), Some("-90"), "{element}");
    let back = open_bytes(saved.bytes);
    let read = back.doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    assert!((num_of(&read, "TxtAngle").to_degrees() + 90.0).abs() < 1e-9, "the session's turn");
}

/// Two saves and reopens of a new shape keep its text turn and write it once each time.
#[test]
fn two_saves_and_reopens_keep_a_new_shapes_text_turn() {
    for degrees in [90.0, -90.0] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let id = o.index.next_id(0).unwrap();
        let mut shape = with_text(rectangle(id, "Title", (2.0, 3.0, 1.0, 4.0)), "Intake");
        put_text_turn(&mut shape, degrees);
        push_shape(&mut o.doc, shape);
        let mut bytes = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("saved: {e}")).bytes;
        for cycle in 0..2 {
            let back = open_bytes(bytes);
            let read = back.doc.pages.get(0).unwrap().shapes.get(1).expect("the new shape reads back").clone();
            assert!((num_of(&read, "TxtAngle").to_degrees() - degrees).abs() < 1e-7, "{degrees}, save {cycle}");
            let again = write_with(&back.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("saved: {e}"));
            let element = text_of(&part(&again.bytes, "content.xml"));
            let geometry = geometry_of(&element);
            assert_eq!(geometry.matches("draw:text-rotate-angle=").count(), 1, "{degrees}, save {cycle}: {element}");
            let want = format!("{degrees}");
            assert_eq!(one_turn(geometry).as_deref(), Some(want.as_str()), "{degrees}, save {cycle}: {element}");
            bytes = again.bytes;
        }
    }
}

/// A text turn that is not a finite number is in no attribute, so the save refuses it in words.
#[test]
fn a_new_shapes_unreadable_text_turn_is_refused_in_words() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    let mut shape = with_text(rectangle(id, "Title", (2.0, 3.0, 1.0, 4.0)), "Intake");
    Arc::make_mut(&mut shape.sheet)
        .cells
        .insert(CellName::new("TxtAngle"), Cell { value: Some(Value::from_text("NaN")), unit: Some(Arc::from("RAD")), ..Cell::default() });
    push_shape(&mut o.doc, shape);
    let e = real(&o.doc, &o.bytes, &o.index).expect_err("a text turn that is no number is refused");
    assert!(e.to_string().contains("text turn"), "{e}");
}
