//! A shape whose saved `LocPinY` (or `LocPinX`) is not what its formula gives with the saved size is saved, and read again with the same numbers: the drawing shows the shape by them.

use diacraft_doc::Document;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use super::{Trip, page, rect, root_style};
use crate::support::odg_build::content_of;

fn cell(name: &str, value: &str, formula: &str) -> String {
    let formula = if formula.is_empty() { String::new() } else { format!(r#" F="{formula}""#) };
    format!(r#"<Cell N="{name}" V="{value}"{formula}/>"#)
}

/// The cells of a shape 2 in wide and `height` high at (4, 5), its pin `place` above its lower side beside the formula of the middle.
fn cells(height: &str, place: &str) -> String {
    [
        cell("PinX", "4", ""),
        cell("PinY", "5", ""),
        cell("Width", "2", ""),
        cell("Height", height, ""),
        cell("LocPinX", "1", "Width*0.5"),
        cell("LocPinY", place, "Height*0.5"),
    ]
    .concat()
}

fn outline() -> String {
    let rows: String = [("MoveTo", 0.0, 0.0), ("LineTo", 2.0, 0.0), ("LineTo", 2.0, 2.0), ("LineTo", 0.0, 0.0)]
        .into_iter()
        .zip(1..)
        .map(|((kind, x, y), ix)| format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#))
        .collect();
    format!(r#"<Section N="Geometry" IX="0">{rows}</Section>"#)
}

fn drawing(shape: &str) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).page(page("", &[rect(1, 2.0, 9.0), shape.to_owned()].concat())).build()
}

/// The number of `name` of the shape 2, and its formula.
fn held(doc: &Document, name: &str) -> (f64, Option<String>) {
    let page = doc.pages.get(0).unwrap();
    let cell = page.shapes.iter().find(|shape| shape.id == 2).unwrap().sheet.cell(name).unwrap().clone();
    (cell.value.as_ref().and_then(|v| v.number()).unwrap_or(f64::NAN), cell.formula.text().map(str::to_owned))
}

#[test]
fn a_shape_whose_saved_pin_is_not_the_middle_of_its_side_keeps_it() {
    let shape = format!(r#"<Shape ID="2" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{}</Shape>"#, cells("2", "0.9479"), outline());
    let trip = Trip::of(&drawing(&shape));
    let after = trip.after();
    assert_eq!(held(&after, "LocPinY"), (0.9479, Some("Height*0.5".to_owned())));
    assert_eq!(held(&after, "PinY"), (5.0, None));
    trip.same();
    let page = trip.before.pages.get(0).unwrap().id;
    trip.holds_after("shape.move", json!({ "page": page, "ids": [2], "dx": 0.5, "dy": 0.25 }));
    // Another program that makes the shape higher gives it the middle of the new height.
    let content = content_of(&trip.bytes());
    let taller = content.replacen(r#"svg:height="2in""#, r#"svg:height="3in""#, 1);
    if taller != content {
        assert_eq!(held(&trip.with_part("content.xml", taller), "Height").0, 3.0);
    }
}

/// A member whose height is no number (its master measures the text), with the place of its pin that the master's height gave.
#[test]
fn a_member_whose_height_is_no_number_is_saved() {
    let inner = format!(
        r#"<Shape ID="6" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{}</Shape>"#,
        [cell("PinX", "1", ""), cell("PinY", "1", ""), cell("Width", "1.5", ""), cell("Height", "0.25", ""), cell("LocPinX", "0.75", "")].concat()
            + &cell("LocPinY", "0.125", "Height*0.5"),
        outline()
    );
    let group = |attrs: &str, cells: &str, members: &str| format!(r#"<Shape {attrs} Type="Group">{cells}<Shapes>{members}</Shapes></Shape>"#);
    let frame = [("PinX", "1"), ("PinY", "1"), ("Width", "2"), ("Height", "2"), ("LocPinX", "1"), ("LocPinY", "1")];
    let master = group(r#"ID="5" LineStyle="0" FillStyle="0" TextStyle="0""#, &frame.map(|(name, value)| cell(name, value, "")).concat(), &inner);
    let member = format!(r#"<Shape ID="3" Type="Shape" MasterShape="6">{}{}</Shape>"#, cell("Height", "NaN", "Inh"), cell("LocPinY", "0.125", "Inh"));
    let instance = group(r#"ID="2" Master="1""#, &[cell("PinX", "4", ""), cell("PinY", "5", "")].concat(), &member);
    let bytes = VsdxBuilder::new()
        .styles(&root_style(""))
        .master(MasterSpec::new(1, "Label").shapes(&master))
        .page(page("", &[rect(1, 2.0, 9.0), instance].concat()))
        .build();
    Trip::of(&bytes).same();
}

/// The shape `id` 1 in by 1 in at (1, 1) of its parent, with the formula `pin` on `PinX` and `more`, and **no place of the pin**: neither the shape nor a master states one, and the shape is drawn from its
/// lower left corner.
fn without_a_place(id: u32, pin: &str, more: &str) -> String {
    let frame = [cell("PinX", "1", pin), cell("PinY", "1", ""), cell("Width", "1", ""), cell("Height", "1", "")].concat();
    format!(r#"<Shape ID="{id}" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{frame}{more}{}</Shape>"#, outline())
}

/// The group 2, 4 in by 4 in at (4, 5), with `more` beside its frame and the members `members`.
fn group_of(more: &str, members: &str) -> String {
    let frame = [
        cell("PinX", "4", ""),
        cell("PinY", "5", ""),
        cell("Width", "4", ""),
        cell("Height", "4", ""),
        cell("LocPinX", "2", "Width*0.5"),
        cell("LocPinY", "2", "Height*0.5"),
    ]
    .concat();
    format!(r#"<Shape ID="2" Type="Group" LineStyle="0" FillStyle="0" TextStyle="0">{frame}{more}<Shapes>{members}</Shapes></Shape>"#)
}

/// A shape with no `LocPinX` and no `LocPinY` stands where it stood: on the page, in a group, in a group of a master's instance, turned, flipped, and with a formula on its pin.
#[test]
fn a_shape_that_states_no_place_of_its_pin_stands_where_it_stood() {
    let turn = cell("Angle", "0.3", "");
    let flip = cell("FlipX", "1", "");
    let of_the_group = "Sheet.2!Width*0.25";
    let drawings = [
        ("on the page", without_a_place(2, "", "")),
        ("turned on the page", without_a_place(2, "", &turn)),
        ("in a group", group_of("", &without_a_place(3, "", ""))),
        ("in a group, by a formula", group_of("", &without_a_place(3, of_the_group, ""))),
        ("turned in a group", group_of("", &without_a_place(3, of_the_group, &turn))),
        ("in a turned group", group_of(&turn, &without_a_place(3, of_the_group, ""))),
        ("in a turned and flipped group", group_of(&(turn.clone() + &flip), &without_a_place(3, "", ""))),
        ("flipped in a turned group", group_of(&turn, &without_a_place(3, "", &flip))),
    ];
    for (name, shape) in drawings {
        println!("{name}");
        Trip::of(&drawing(&shape)).same();
    }
    let master = group_of("", &without_a_place(6, "", "")).replace(r#"ID="2""#, r#"ID="5""#);
    let instance = [cell("PinX", "4", ""), cell("PinY", "5", "")].concat();
    let instance = format!(r#"<Shape ID="2" Type="Group" Master="1">{instance}<Shapes><Shape ID="3" MasterShape="6"/></Shapes></Shape>"#);
    let made = VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Made").shapes(&master));
    Trip::of(&made.page(page("", &[rect(1, 2.0, 9.0), instance].concat())).build()).same();
}

/// Another program that moves such a shape moves it: its pin follows the lower left corner.
#[test]
fn a_shape_that_states_no_place_of_its_pin_follows_another_programs_move() {
    let trip = Trip::of(&drawing(&without_a_place(2, "", "")));
    let content = content_of(&trip.bytes());
    let moved = content.replacen(r#"svg:x="2.54cm" svg:y="22.86cm""#, r#"svg:x="7.62cm" svg:y="22.86cm""#, 1);
    assert_ne!(moved, content, "the shape is written at its corner: {content}");
    assert_eq!(held(&trip.with_part("content.xml", moved), "PinX"), (3.0, None));
}
