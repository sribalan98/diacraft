//! The formula of a glued end that the glue of the file does not say: that of a point where the connection names the whole shape or another point, and the walk round the shape that an end takes from its
//! master. Each comes back, and the end does in the file opened again what it does in the drawing that was never saved.

use diacraft_doc::{Cell, CellAddr, CellName, Connect, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::check::explain_odg;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;
use std::sync::Arc;

use super::{Trip, cells, differences, lines, page, rect, root_style};
use crate::run;

const ENDS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// The walks of the begin and of the end.
const WALKS: [&str; 2] = ["_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)", "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"];

/// The formula of the point `n` (from 1) of the shape `id`.
fn point(id: u32, n: u32) -> String {
    format!("PAR(PNT(Sheet.{id}!Connections.X{n},Sheet.{id}!Connections.Y{n}))")
}

/// The rectangle `id` with two connection points, at the middle of its left and of its right side.
fn box_with_points(id: u32, x: f64, y: f64) -> String {
    let row = |ix: u32, x: f64| format!(r#"<Row T="Connection" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="0.5"/></Row>"#);
    rect(id, x, y).replace("<Text>", &format!(r#"<Section N="Connection">{}{}</Section><Text>"#, row(0, 0.0), row(1, 2.0)))
}

/// The cells of a line from (4, 8) to (5, 5) with the formulas of its two ends, and its path.
fn line_cells([begin, end]: [&str; 2]) -> String {
    let frame = cells(&[
        ("PinX", 4.5, ""),
        ("PinY", 6.5, ""),
        ("Width", 1.0, ""),
        ("Height", -3.0, ""),
        ("LocPinX", 0.5, ""),
        ("LocPinY", -1.5, ""),
        ("BeginX", 4.0, begin),
        ("BeginY", 8.0, begin),
        ("EndX", 5.0, end),
        ("EndY", 5.0, end),
        ("WalkPreference", 0.0, ""),
    ]);
    frame + &lines(&[(0.0, 0.0), (1.0, -3.0)])
}

/// The rows that glue the begin of the line 3 to the shape 1 and its end to the shape 2, each with the cell and the part it names.
fn rows(begin: (&str, u32), end: (&str, u32)) -> String {
    let row = |from: (&str, u32), to: u32, (cell, part): (&str, u32)| {
        format!(r#"<Connect FromSheet="3" FromCell="{}" FromPart="{}" ToSheet="{to}" ToCell="{cell}" ToPart="{part}"/>"#, from.0, from.1)
    };
    row(("BeginX", 9), 1, begin) + &row(("EndX", 12), 2, end)
}

/// The line with the formulas `ends` in its own cells, between the shapes 1 and 2.
fn own(ends: [&str; 2], rows: &str) -> Vec<u8> {
    let line = format!(r#"<Shape ID="3" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}</Shape>"#, line_cells(ends));
    let shapes = [box_with_points(1, 3.0, 8.0), box_with_points(2, 6.0, 5.0), line].concat();
    VsdxBuilder::new().styles(&root_style("")).page(page("", &shapes).connects(rows)).build()
}

/// The shape of a master whose ends walk.
fn walking(id: u32) -> String {
    format!(r#"<Shape ID="{id}" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}</Shape>"#, line_cells(WALKS))
}

/// The line 3 as an instance of a master that holds nothing of its own.
fn of_a_master(rows: &str) -> Vec<u8> {
    let line = r#"<Shape ID="3" Type="Shape" Master="1"/>"#;
    let shapes = [&box_with_points(1, 3.0, 8.0), &box_with_points(2, 6.0, 5.0), line].concat();
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Made").shapes(&walking(5))).page(page("", &shapes).connects(rows)).build()
}

/// A group whose members 1, 2 and 3 hold nothing of their own: two boxes and the line between them.
fn of_a_member(rows: &str) -> Vec<u8> {
    let frame = cells(&[("PinX", 4.0, ""), ("PinY", 5.0, ""), ("Width", 8.0, ""), ("Height", 10.0, ""), ("LocPinX", 4.0, ""), ("LocPinY", 5.0, "")]);
    let members = [box_with_points(6, 3.0, 8.0), box_with_points(7, 6.0, 5.0), walking(8)].concat();
    let master = format!(r#"<Shape ID="5" Type="Group" LineStyle="0" FillStyle="0" TextStyle="0">{frame}<Shapes>{members}</Shapes></Shape>"#);
    let members = [(1, 6), (2, 7), (3, 8)].map(|(id, of)| format!(r#"<Shape ID="{id}" Type="Shape" MasterShape="{of}"/>"#)).concat();
    let place = cells(&[("PinX", 4.25, ""), ("PinY", 5.5, "")]);
    let group = format!(r#"<Shape ID="9" Type="Group" Master="1">{place}<Shapes>{members}</Shapes></Shape>"#);
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Made").shapes(&master)).page(page("", &group).connects(rows)).build()
}

/// What the ends of the shape at `path` resolve to: the value and the formula of each.
fn ends(doc: &Document, path: &[u32]) -> Vec<(f64, Option<String>)> {
    let resolver = Resolver::new(doc);
    let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).unwrap().id), path: path.to_vec() });
    let end = |name: &&str| {
        let found = resolver.resolve(&sheet, &CellAddr::direct(name)).unwrap();
        let value = found.value.cell.and_then(|cell| cell.value.as_ref()?.number()).unwrap();
        ((value * 1e6).round() / 1e6, found.formula.cell.and_then(|cell| cell.formula.text()).map(str::to_owned))
    };
    ENDS.iter().map(end).collect()
}

/// The file holds the ends of the line at `path` with their formulas, and a move of the shape 2 does to them what it does in the drawing that was never saved.
fn kept(what: &str, bytes: &[u8], path: &[u32]) -> Trip {
    let trip = Trip::of(bytes);
    assert!(ends(&trip.before, path).iter().all(|(_, formula)| formula.is_some()), "{what}: each end has a formula");
    assert_eq!(ends(&trip.after(), path), ends(&trip.before, path), "{what}");
    let moved = [trip.first(), trip.open()].map(|mut s| {
        run(&mut s, "shape.move", json!({ "ids": [2], "dx": 0.5, "dy": -1.0 }));
        ends(s.document().unwrap(), path)
    });
    assert_eq!(moved[1], moved[0], "{what}: after a move of the shape");
    assert_ne!(moved[0], ends(&trip.before, path), "{what}: the end follows");
    trip.same();
    trip.holds_after("shape.move", json!({ "ids": [2], "dx": 0.5, "dy": -1.0 }));
    trip
}

/// **Whose the formula of a point is, the connection says**: the reader gives an end that formula where the connection names the point, so it is the drawing's where the connection names the whole shape or
/// another point.
#[test]
fn the_formula_of_a_point_that_the_connection_does_not_name_comes_back() {
    let (begin, end) = (point(1, 2), point(2, 1));
    for (what, rows) in [
        ("the whole of each shape", rows(("PinX", 3), ("PinX", 3))),
        ("another point of each shape", rows(("Connections.X1", 100), ("Connections.X2", 101))),
        ("the whole of one shape", rows(("PinX", 3), ("Connections.X1", 100))),
    ] {
        kept(what, &own([&begin, &end], &rows), &[2]);
    }
}

#[test]
fn an_end_that_walks_by_the_formula_of_its_master_goes_on_walking() {
    let whole = rows(("PinX", 3), ("PinX", 3));
    let trip = kept("a line of the page", &of_a_master(&whole), &[2]);
    assert!(ends(&trip.before, &[2]).iter().zip([WALKS[0], WALKS[0], WALKS[1], WALKS[1]]).all(|((_, found), walk)| found.as_deref() == Some(walk)));
    kept("a line of a group", &of_a_member(&whole), &[0, 2]);
    kept("a line of the page on a point", &of_a_master(&rows(("PinX", 3), ("Connections.X1", 100))), &[2]);
}

/// **The check asks the connection too**: an end whose formula is gone, and is not what the reader makes of the connection, is a difference.
#[test]
fn a_formula_of_an_end_that_a_file_lost_is_a_difference() {
    let whole = rows(("PinX", 3), ("PinX", 3));
    let (begin, end) = (point(1, 2), point(2, 1));
    for (what, bytes) in [("a point", own([&begin, &end], &whole)), ("a walk of the master", of_a_master(&whole))] {
        let trip = Trip::of(&bytes);
        let mut lost = trip.after();
        let line = Arc::make_mut(Arc::make_mut(lost.pages.get_mut(0).unwrap()).shapes.get_mut(2).unwrap());
        for (name, (value, _)) in ENDS.iter().zip(ends(&trip.before, &[2])) {
            Arc::make_mut(&mut line.sheet).cells.insert(CellName::new(name), Cell::number(value));
        }
        let found = explain_odg(&trip.before, &lost);
        assert_eq!(found.len(), 4, "{what}: {found:?}");
        assert!(ENDS.iter().all(|name| found.iter().any(|line| line.contains(name) && line.contains("formula"))), "{what}: {found:?}");
    }
}

/// The formula of the point that the connection names is the glue's, and the file says it by the connection alone.
#[test]
fn the_formula_of_the_point_of_the_connection_is_said_by_the_glue_alone() {
    let trip = Trip::of(&own([&point(1, 2), &point(2, 1)], &rows(("Connections.X2", 101), ("Connections.X1", 100))));
    let content = crate::support::odg_build::content_of(&trip.bytes());
    assert!(!content.contains("PAR(PNT("), "{content}");
    let glue: Vec<Option<u32>> = trip.after().pages.get(0).unwrap().connects.iter().map(|row: &Connect| row.to_part).collect();
    assert_eq!(glue, [Some(101), Some(100)]);
    assert_eq!(ends(&trip.after(), &[2]), ends(&trip.before, &[2]));
    assert_eq!(differences(&trip.before, &trip.after()), Vec::<String>::new());
    trip.same();
}
