//! A shape with two sections of one name: DiaCraft's data in the `.odg` holds both, on a shape, on the words of a group and in a group's entry of the document file.

use diacraft_doc::{Document, Shape};
use serde_json::json;

use super::{Trip, cells, drawing, lines, rect, shape};

const FRAME: [(&str, f64, &str); 6] =
    [("PinX", 3.0, ""), ("PinY", 7.0, ""), ("Width", 4.0, ""), ("Height", 3.0, ""), ("LocPinX", 2.0, "Width*0.5"), ("LocPinY", 1.5, "Height*0.5")];

/// A section `name` with one row that holds the cell `cell` with the value `value`.
fn section(name: &str, cell: &str, value: &str) -> String {
    let row = if name == "User" { format!(r#"<Row N="Row_{value}">"#) } else { r#"<Row IX="0">"#.to_owned() };
    format!(r#"<Section N="{name}">{row}<Cell N="{cell}" V="{value}"/></Row></Section>"#)
}

/// How many sections of each name the shape `id` of the page holds.
fn count(doc: &Document, id: u32, name: &str) -> usize {
    fn find(shape: &Shape, id: u32) -> Option<&Shape> {
        if shape.id == id { Some(shape) } else { shape.children.iter().find_map(|child| find(child, id)) }
    }
    let shape = doc.pages.get(0).unwrap().shapes.iter().find_map(|shape| find(shape, id)).unwrap();
    shape.sheet.sections.iter().filter(|s| s.name.as_str() == name).count()
}

#[test]
fn a_shape_with_two_sections_of_one_name_keeps_both() {
    for (name, sections) in [
        ("User", [section("User", "Value", "1"), section("User", "Value", "2")].concat()),
        ("Character", [section("Character", "Color", "#ff0000"), section("Character", "Color", "#0000ff")].concat()),
        ("Paragraph", [section("Paragraph", "HorzAlign", "0"), section("Paragraph", "HorzAlign", "2")].concat()),
        ("Geometry", [lines(&[(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 0.0)]), lines(&[(0.0, 0.0), (1.0, 1.0)])].concat()),
    ] {
        let own = shape(1, r#"Type="Shape""#, &format!("{}{sections}<Text>words</Text>", cells(&FRAME)));
        let trip = Trip::of(&drawing(&[own, rect(2, 7.0, 3.0)].concat()));
        assert_eq!((count(&trip.before, 1, name), count(&trip.after(), 1, name)), (2, 2), "{name}");
        trip.same();
        trip.holds_after("shape.format", json!({ "ids": [1], "line": "#123456" }));
    }
}

/// The words of a group are on the face that shows them, whose style carries the rows of its text; its other sections are in its entry.
#[test]
fn a_group_with_two_sections_of_one_name_keeps_both() {
    for (name, sections) in [
        ("Character", [section("Character", "Color", "#ff0000"), section("Character", "Color", "#0000ff")].concat()),
        ("Paragraph", [section("Paragraph", "HorzAlign", "0"), section("Paragraph", "HorzAlign", "2")].concat()),
        ("User", [section("User", "Value", "1"), section("User", "Value", "2")].concat()),
    ] {
        // Two members of one frame, each turned by an angle written as minus 0.
        let member = |id: u32| rect(id, 2.0, 1.0).replace(r#"<Cell N="Width" V="2"/>"#, r#"<Cell N="Width" V="2"/><Cell N="Angle" V="-0"/>"#);
        let inner = format!("{}{sections}<Text>words</Text><Shapes>{}{}</Shapes>", cells(&FRAME), member(2), member(3));
        let trip = Trip::of(&drawing(&shape(1, r#"Type="Group" NameU="Pair" Name="Pair""#, &inner)));
        assert_eq!((count(&trip.before, 1, name), count(&trip.after(), 1, name)), (2, 2), "{name}");
        trip.same();
    }
}
