//! A shape that deletes a row or a section of its master's outline or connection points (`Del`) has none of it in the saved file either: the file keeps the link to the master, and a deletion it does not say
//! would give the master's row back.

use super::{Trip, page, rect, root_style};
use crate::support::odg_build::content_of;
use diacraft_doc::{Document, Owner, Resolver, SectionKey, ShapeRef, SheetRef};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

fn row(kind: &str, ix: u32, x: f64, y: f64) -> String {
    format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#)
}

fn deleted(ix: u32) -> String {
    format!(r#"<Row IX="{ix}" Del="1"/>"#)
}

fn point(ix: u32, x: f64, y: f64) -> String {
    format!(r#"<Row T="Connection" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#)
}

fn outline(ix: u32, no_fill: u8, rows: &[String]) -> String {
    format!(r#"<Section N="Geometry" IX="{ix}"><Cell N="NoFill" V="{no_fill}"/>{}</Section>"#, rows.concat())
}

fn frame(x: f64, y: f64, w: f64, h: f64) -> String {
    let cell = |name: &str, value: f64| format!(r#"<Cell N="{name}" V="{value}"/>"#);
    [cell("PinX", x), cell("PinY", y), cell("Width", w), cell("Height", h), cell("LocPinX", w / 2.0), cell("LocPinY", h / 2.0)].concat()
}

/// The master of the connector: a line with a corner. The master of the box: two outlines and five connection points.
fn drawing(shapes: &str, connects: &str) -> Vec<u8> {
    let ends = r#"<Cell N="BeginX" V="0"/><Cell N="BeginY" V="0"/><Cell N="EndX" V="1"/><Cell N="EndY" V="1"/>"#;
    let corner = outline(0, 1, &[row("MoveTo", 1, 0.0, 0.0), row("LineTo", 2, 0.0, 1.0), row("LineTo", 3, 1.0, 1.0)]);
    let connector =
        format!(r#"<Shape ID="6" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{ends}{corner}</Shape>"#, frame(0.5, 0.5, 1.0, 1.0));
    let square = outline(
        0,
        0,
        &[
            row("MoveTo", 1, 0.0, 0.0),
            row("LineTo", 2, 2.0, 0.0),
            row("LineTo", 3, 2.0, 1.0),
            row("LineTo", 4, 1.0, 1.5),
            row("LineTo", 5, 0.0, 1.0),
            row("LineTo", 6, 0.0, 0.0),
        ],
    );
    let bar = outline(1, 1, &[row("MoveTo", 1, 0.0, 0.5), row("LineTo", 2, 2.0, 0.5)]);
    let points: String = [(0, 1.0, 1.0), (1, 0.0, 0.5), (2, 1.0, 0.0), (3, 2.0, 0.5), (4, 0.5, 0.25)].map(|(ix, x, y)| point(ix, x, y)).concat();
    let house = format!(
        r#"<Shape ID="5" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{square}{bar}<Section N="Connection">{points}</Section></Shape>"#,
        frame(1.0, 0.5, 2.0, 1.0)
    );
    VsdxBuilder::new()
        .styles(&root_style(""))
        .master(MasterSpec::new(1, "Corner").shapes(&connector))
        .master(MasterSpec::new(2, "House").shapes(&house))
        .page(page("", &[rect(1, 2.0, 9.0), rect(2, 2.0, 5.0), shapes.to_owned()].concat()).connects(connects))
        .build()
}

/// The box of the master House with its own `sections`.
fn house(id: u32, x: f64, y: f64, sections: &str) -> String {
    format!(r#"<Shape ID="{id}" Type="Shape" Master="2">{}{sections}</Shape>"#, frame(x, y, 2.0, 1.0))
}

/// How many rows the section of the shape at `path` (its places among the shapes) of the first page resolves to; `None` for a shape that has no such section.
fn rows(doc: &Document, path: &[u32], section: &str, ix: Option<u32>) -> Option<usize> {
    let resolver = Resolver::new(doc);
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).unwrap().id), path: path.to_vec() });
    let held = resolver.effective_sections(&at, section).unwrap();
    held.iter().any(|key| key.ix == ix).then(|| resolver.effective_rows(&at, &SectionKey::new(section, ix)).unwrap().len())
}

/// **What is deleted stays deleted**, whatever the shape is, and the file draws no more than the drawing does.
#[test]
fn what_a_shape_deletes_of_its_master_does_not_come_back_from_the_file() {
    let line = [row("MoveTo", 1, 0.125, 0.0), row("LineTo", 2, 0.125, -3.0), deleted(3)];
    let ends = r#"<Cell N="BeginX" V="2"/><Cell N="BeginY" V="8.5"/><Cell N="EndX" V="2"/><Cell N="EndY" V="5.5"/>"#;
    let connector =
        |id: u32| format!(r#"<Shape ID="{id}" Type="Shape" Master="1">{}{ends}{}</Shape>"#, frame(2.0, 7.0, 0.25, -3.0), outline(0, 1, &line));
    let glue = concat!(
        r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="PinX" ToPart="3"/>"#,
        r#"<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="PinX" ToPart="3"/>"#
    );
    let no_gable = outline(0, 0, &[deleted(4)]);
    let no_bar = r#"<Section N="Geometry" IX="1" Del="1"/>"#;
    let no_point = format!(r#"<Section N="Connection">{}</Section>"#, deleted(4));
    let group = |member: &str| {
        format!(
            r#"<Shape ID="8" Type="Group" LineStyle="0" FillStyle="0" TextStyle="0">{}<Shapes>{member}</Shapes></Shape>"#,
            frame(5.0, 7.0, 2.0, 1.0)
        )
    };
    type Case<'a> = (&'a str, String, &'a str, &'a [u32], (&'a str, Option<u32>), Option<usize>);
    let cases: Vec<Case<'_>> = vec![
        ("a connector's corner", connector(3), glue, &[2], ("Geometry", Some(0)), Some(2)),
        ("a free line's corner", connector(3), "", &[2], ("Geometry", Some(0)), Some(2)),
        ("a corner of a box", house(3, 5.0, 7.0, &no_gable), "", &[2], ("Geometry", Some(0)), Some(5)),
        ("an outline of a box", house(3, 5.0, 7.0, no_bar), "", &[2], ("Geometry", Some(1)), None),
        ("a connection point of a box", house(3, 5.0, 7.0, &no_point), "", &[2], ("Connection", None), Some(4)),
        (
            "a corner, an outline and a point",
            house(3, 5.0, 7.0, &[no_gable.as_str(), no_bar, &no_point].concat()),
            "",
            &[2],
            ("Geometry", Some(1)),
            None,
        ),
        ("a corner of a member of a group", group(&house(9, 1.0, 0.5, &no_gable)), "", &[2, 0], ("Geometry", Some(0)), Some(5)),
        ("a connector in a group", group(&connector(9)), "", &[2, 0], ("Geometry", Some(0)), Some(2)),
    ];
    for (what, shapes, connects, path, (section, ix), left) in cases {
        let trip = Trip::of(&drawing(&shapes, connects));
        assert_eq!(rows(&trip.before, path, section, ix), left, "{what}: the drawing");
        assert_eq!(rows(&trip.after(), path, section, ix), left, "{what}: the file\n{}", content_of(&trip.bytes()));
        trip.same();
    }
}

/// A connector that deletes its master's corner is routed anew when it is moved after the file is opened, and a save into the file writes the route it has then.
#[test]
fn a_connector_that_deletes_a_row_is_edited_in_the_file() {
    let line = [row("MoveTo", 1, 0.125, 0.0), row("LineTo", 2, 0.125, -3.0), deleted(3)];
    let ends = r#"<Cell N="BeginX" V="4"/><Cell N="BeginY" V="8.5"/><Cell N="EndX" V="4"/><Cell N="EndY" V="5.5"/>"#;
    let shape = format!(r#"<Shape ID="3" Type="Shape" Master="1">{}{ends}{}</Shape>"#, frame(4.0, 7.0, 0.25, -3.0), outline(0, 1, &line));
    let trip = Trip::of(&drawing(&shape, ""));
    let after = trip.holds_after("shape.move", json!({ "ids": [3], "dx": 1.0, "dy": 0.0 }));
    assert_eq!(rows(&after, &[2], "Geometry", Some(0)), Some(2));
}
