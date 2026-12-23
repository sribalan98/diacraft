//! Connections worked out from glue formulas, in the engine: a drawing whose page holds no
//! `Connect` element for shapes its formulas glue to others is opened, and **everything that reads connections reads the derived records as it reads the file's**: a move of the
//! shape glued to and its undo, the glue a connector query gives, a reconnect, and the saves to each format with a reopen. The page is the (`diacraft_testkit::book_glue`).

use diacraft_doc::{Connect, Document, Owner, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::{EndGlue, connector_info};
use diacraft_testkit::book_glue::{drawing, line, loc, offset, pinned, rail, rectangle};
use diacraft_testkit::package::{cell, cell_f, shape};
use serde_json::json;

use crate::draw::connect::connectors::connect_whole::reopened;
use crate::draw::shapes::edit::doc;
use crate::draw::shapes::edit_foreign::Dir;
use crate::run;

/// The page of the drawing, as its file numbers it.
const PAGE: u32 = 1;

/// A connection as (from, from cell, to, to part, derived).
type Record = (u32, String, u32, Option<u32>, bool);

/// Each `Connection` row of shape `id`: its `IX`, and each cell's name, formula and number, in name order.
type Point = (Option<u32>, Vec<(String, Option<String>, Option<f64>)>);

/// A session that has opened `shapes` from a VSDX file in `dir`.
fn opened(dir: &Dir, shapes: &[String]) -> Session {
    let path = dir.path("in.vsdx");
    std::fs::write(&path, drawing(shapes, None)).unwrap();
    reopened(&path)
}

/// The connections of the page as (from, from cell, to, to part, derived).
fn rows(d: &Document) -> Vec<Record> {
    d.page(PAGE)
        .unwrap()
        .connects
        .iter()
        .map(|c: &Connect| (c.from_sheet, c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet, c.to_part, c.derived))
        .collect()
}

/// The number shape `id` holds for `cell`.
fn number(d: &Document, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(PAGE), id).unwrap();
    d.shape(&at)
        .unwrap()
        .sheet
        .cell(cell)
        .and_then(|c| c.value.as_ref())
        .and_then(Value::number)
        .unwrap_or_else(|| panic!("shape {id} has no number in {cell}"))
}

fn ends(d: &Document) -> [f64; 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| number(d, 2, cell))
}

fn pin(d: &Document, id: u32) -> (f64, f64) {
    (number(d, id, "PinX"), number(d, id, "PinY"))
}

#[track_caller]
fn near(got: &[f64], want: &[f64], what: &str) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9), "{what}: {got:?}, expected {want:?}");
}

/// The page part of a VSDX file, as text.
fn page_xml(path: &str) -> String {
    crate::draw::connect::connectors::connect_walkglue::page_xml(path)
}

fn line_rows() -> Vec<Record> {
    vec![(2, "BeginX".to_owned(), 1, Some(100), true), (2, "EndX".to_owned(), 1, Some(102), true)]
}

fn pin_rows() -> Vec<Record> {
    vec![(20, "PinX".to_owned(), 10, Some(101), true), (20, "Angle".to_owned(), 10, Some(101), true)]
}

#[test]
fn v1_moving_the_rectangle_takes_both_ends_along_keeps_the_two_connections_and_undo_puts_them_back() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rectangle(), rail(), line()]);
    assert_eq!(rows(doc(&s)), line_rows(), "On open");
    near(&ends(doc(&s)), &[2.0, 5.0, 4.0, 5.0], "the ends as the file has them");
    run(&mut s, "shape.move", json!({ "page": PAGE, "ids": [1], "dx": 1.0, "dy": 0.0 }));
    near(&ends(doc(&s)), &[3.0, 5.0, 5.0, 5.0], "both ends move with the rectangle");
    assert_eq!(rows(doc(&s)), line_rows(), "the two connections stay");
    run(&mut s, "edit.undo", json!({}));
    near(&ends(doc(&s)), &[2.0, 5.0, 4.0, 5.0], "undo puts both ends back");
    assert_eq!(rows(doc(&s)), line_rows());
}

#[test]
fn v3_moving_the_rail_takes_the_pinned_shape_along_with_both_connections_and_undo_puts_it_back() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rectangle(), rail(), pinned()]);
    assert_eq!(rows(doc(&s)), pin_rows(), "On open");
    near(&[pin(doc(&s), 20).0, pin(doc(&s), 20).1], &[4.0, 2.0], "shape 20 as the file has it");
    run(&mut s, "shape.move", json!({ "page": PAGE, "ids": [10], "dx": 0.0, "dy": 1.0 }));
    near(&[pin(doc(&s), 20).0, pin(doc(&s), 20).1], &[4.0, 3.0], "shape 20 goes to (4 in, 3 in)");
    assert_eq!(rows(doc(&s)), pin_rows(), "and keeps both connections");
    run(&mut s, "edit.undo", json!({}));
    near(&[pin(doc(&s), 20).0, pin(doc(&s), 20).1], &[4.0, 2.0], "undo puts it back");
    assert_eq!(rows(doc(&s)), pin_rows());
}

#[test]
fn the_glue_a_connector_query_gives_is_the_derived_record_s() {
    let dir = Dir::new();
    let s = opened(&dir, &[rectangle(), rail(), line()]);
    let info = connector_info(doc(&s), PAGE, 2);
    assert_eq!(info.begin, Some(EndGlue::Point { shape: 1, index: 0 }));
    assert_eq!(info.end, Some(EndGlue::Point { shape: 1, index: 2 }));
}

#[test]
fn a_reconnected_end_gets_a_record_of_its_own_that_a_save_writes_and_undo_brings_the_derived_one_back() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rectangle(), rail(), line()]);
    run(&mut s, "connector.reconnect", json!({ "page": PAGE, "id": 2, "end": "begin", "target": { "id": 1, "point": 1 } }));
    let after = rows(doc(&s));
    assert!(after.contains(&(2, "BeginX".to_owned(), 1, Some(101), false)), "the begin is glued to row 2 by a record of its own: {after:?}");
    assert!(after.contains(&(2, "EndX".to_owned(), 1, Some(102), true)), "the end keeps its derived record: {after:?}");
    assert_eq!(after.len(), 2, "{after:?}");
    let path = dir.path("reconnected.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let xml = page_xml(&path);
    assert_eq!(xml.matches("<Connect ").count(), 1, "the record of the edit is written and the derived one is not: {xml}");
    let again = reopened(&path);
    let mut back = rows(doc(&again));
    back.sort();
    let mut want = after.clone();
    want.sort();
    assert_eq!(back, want, "a reopen lists the same: the file's record and the derived one");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(rows(doc(&s)), line_rows(), "undo brings back the two derived records");
}

#[test]
fn every_save_keeps_the_count_on_reopen_and_vsdx_and_diacraft_store_no_derived_record() {
    let dir = Dir::new();
    let shapes = [rectangle(), rail(), line(), pinned(), offset()];
    let mut s = opened(&dir, &shapes);
    let before = rows(doc(&s));
    assert_eq!(before.len(), 5, "2 + 2 + 1: {before:?}");
    // VSDX and `.diacraft`: no record is stored, and the open derives them again, so each reopened record is still a derived one.
    for name in ["again.vsdx", "again.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        if name.ends_with(".vsdx") {
            assert!(!page_xml(&path).contains("<Connect "), "{name}: the page holds no Connect element");
        }
        let back = reopened(&path);
        assert_eq!(rows(doc(&back)), before, "{name}: the same five records, derived again on open");
    }
}

/// A shape 50 whose pin is glued to row 2 (the top midpoint) of rectangle 1, with its angle tied to it.
fn pinned_on_the_rectangle() -> String {
    let glue = loc(1, 2);
    shape(
        50,
        &[
            cell_f("PinX", "3", &glue),
            cell_f("PinY", "5.5", &glue),
            cell("Width", "0.5"),
            cell("Height", "0.25"),
            cell("LocPinX", "0.25"),
            cell("LocPinY", "0.125"),
            cell_f("Angle", "0", "ANGLETOPAR(0 deg,Sheet.1!EventXFMod,EventXFMod)"),
        ]
        .concat(),
    )
}

/// An `.odg` holds a connector's glue as the file's glue, which its reopen reads as a record of the file's, and keeps the formulas of a pin glued by `LOCTOPAR` and of its angle tied by
/// `ANGLETOPAR` in DiaCraft's own data, from which the open works the pin's and the angle's records out again (the rectangle's connection points are glue points of the `.odg`). The
/// angle is 0, and its formula is not the default, so the `.odg` keeps it .
#[test]
fn an_odg_save_keeps_the_line_s_glue_as_odf_glue_and_its_open_derives_the_pin_s_again() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rectangle(), line(), pinned_on_the_rectangle()]);
    let before = rows(doc(&s));
    assert_eq!(before.len(), 4, "{before:?}");
    let path = dir.path("again.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let back = reopened(&path);
    let mut got = rows(doc(&back));
    got.sort();
    let mut want = vec![
        (2, "BeginX".to_owned(), 1, Some(100), false),
        (2, "EndX".to_owned(), 1, Some(102), false),
        (50, "PinX".to_owned(), 1, Some(101), true),
        (50, "Angle".to_owned(), 1, Some(101), true),
    ];
    want.sort();
    assert_eq!(got, want, "the line's two records, now the file's, and the pin's and the angle's, derived again");
    assert_eq!(
        formula(doc(&back), 50, "Angle").as_deref(),
        Some("ANGLETOPAR(0 deg,Sheet.1!EventXFMod,EventXFMod)"),
        "the angle's formula comes back"
    );
}

/// The formula shape `id` holds for `cell`, as text.
fn formula(d: &Document, id: u32, cell: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(PAGE), id).unwrap();
    d.shape(&at).unwrap().sheet.cell(cell).and_then(|c| c.formula.text()).map(str::to_owned)
}

/// The `X` and `Y` formulas of each `Connection` row shape `id` holds.
fn connection_rows(d: &Document, id: u32) -> Vec<(Option<String>, Option<String>)> {
    let at = d.find_shape(Owner::Page(PAGE), id).unwrap();
    let shape = d.shape(&at).unwrap();
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Connection")
        .flat_map(|s| s.rows.iter())
        .map(|r| {
            let f = |n: &str| r.cells.get(n).and_then(|c| c.formula.text()).map(str::to_owned);
            (f("X"), f("Y"))
        })
        .collect()
}

/// The page saved as `.odg` : the rail, a 1-D shape, keeps its three connection points and shape 20 its `ANGLETOPAR` formula of a 0 angle, so a pin glued to
/// a line reopens with both its records derived again, as they were before the save.
#[test]
fn an_odg_save_keeps_a_line_s_connection_points_and_an_angle_of_0_s_formula_so_the_pin_glued_to_it_keeps_both_records() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rectangle(), rail(), pinned()]);
    assert_eq!(rows(doc(&s)), pin_rows(), "On open");
    let rail_rows = connection_rows(doc(&s), 10);
    assert_eq!(rail_rows.len(), 3, "{rail_rows:?}");
    let path = dir.path("rail.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let back = reopened(&path);
    assert_eq!(connection_rows(doc(&back), 10), rail_rows, "the rail's three connection points come back, with their formulas");
    assert_eq!(
        formula(doc(&back), 20, "Angle").as_deref(),
        Some("ANGLETOPAR(0 deg,Sheet.10!EventXFMod,EventXFMod)"),
        "the angle's formula comes back"
    );
    assert_eq!(rows(doc(&back)), pin_rows(), "the pin's and the angle's records, derived again on open");
}

fn connection_section(d: &Document, id: u32) -> Vec<Point> {
    let at = d.find_shape(Owner::Page(PAGE), id).unwrap();
    let shape = d.shape(&at).unwrap();
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Connection")
        .flat_map(|s| s.rows.iter())
        .map(|r| {
            let mut cells: Vec<_> = r
                .cells
                .iter()
                .map(|(name, c)| (name.as_str().to_owned(), c.formula.text().map(str::to_owned), c.value.as_ref().and_then(Value::number)))
                .collect();
            cells.sort_by(|a, b| a.0.cmp(&b.0));
            (r.ix, cells)
        })
        .collect()
}

/// A line 60 from (1 in, 7 in) to (5 in, 7 in) whose connection points hold every cell a row has: a point by formula with a way out, one by number with a type, and one at the end
/// by formula with no way out.
fn line_with_points() -> String {
    let row = |ix: u32, cells: &[String]| format!(r#"<Row IX="{ix}">{}</Row>"#, cells.concat());
    let rows = [
        row(0, &[cell_f("X", "1", "Width*0.25"), cell("Y", "0"), cell("DirX", "0"), cell("DirY", "1"), cell("Type", "0")]),
        row(1, &[cell("X", "2.5"), cell("Y", "0"), cell("DirX", "-1"), cell("DirY", "0"), cell("Type", "1")]),
        row(2, &[cell_f("X", "4", "Width"), cell_f("Y", "0", "Height*0.5"), cell("Type", "2")]),
    ]
    .concat();
    let path = r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="4" F="Width"/><Cell N="Y" V="0"/></Row></Section>"#;
    shape(
        60,
        &[
            cell_f("PinX", "3", "(BeginX+EndX)/2"),
            cell_f("PinY", "7", "(BeginY+EndY)/2"),
            cell_f("Width", "4", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
            cell("Height", "0"),
            cell_f("Angle", "0", "ATAN2(EndY-BeginY,EndX-BeginX)"),
            cell_f("LocPinX", "2", "Width*0.5"),
            cell_f("LocPinY", "0", "Height*0.5"),
            cell("BeginX", "1"),
            cell("BeginY", "7"),
            cell("EndX", "5"),
            cell("EndY", "7"),
            path.to_owned(),
            format!(r#"<Section N="Connection">{rows}</Section>"#),
        ]
        .concat(),
    )
}

/// A round trip of a 1-D shape through an `.odg` keeps every one of its `Connection` rows, each cell with its formula and its number .
#[test]
fn an_odg_round_trip_of_a_line_keeps_every_connection_row_it_holds() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rectangle(), line_with_points()]);
    let before = connection_section(doc(&s), 60);
    assert_eq!(before.len(), 3, "{before:?}");
    let path = dir.path("points.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let back = reopened(&path);
    assert_eq!(connection_section(doc(&back), 60), before, "every row of the line comes back as it was");
}

/// The content of the `.odg` a session saves `shapes` to, opened from a VSDX file in `dir` as `name`.
fn odg_content(dir: &Dir, name: &str, shapes: &[String]) -> String {
    let source = dir.path(&format!("{name}.vsdx"));
    std::fs::write(&source, drawing(shapes, None)).unwrap();
    let mut s = reopened(&source);
    let path = dir.path(&format!("{name}.odg"));
    run(&mut s, "file.save_as", json!({ "path": path }));
    crate::support::odg_build::part_of(&std::fs::read(&path).unwrap(), "content.xml")
}

/// **An `Angle` of 0 with the default formula writes nothing** : a rectangle that holds the constant 0, and a line whose `Angle` is the formula of its ends, give the
/// very content a rectangle with no `Angle` cell gives, so keeping a formula of a 0 angle costs the file nothing for every other shape.
#[test]
fn an_angle_of_0_with_the_default_formula_writes_nothing_extra() {
    let dir = Dir::new();
    let with_zero = rectangle().replacen("<Cell N=\"PinX\"", "<Cell N=\"Angle\" V=\"0\"/><Cell N=\"PinX\"", 1);
    assert_ne!(with_zero, rectangle());
    let plain = odg_content(&dir, "plain", &[rectangle(), line()]);
    let zero = odg_content(&dir, "zero", &[with_zero, line()]);
    assert_eq!(zero, plain, "a constant 0 angle writes nothing");
    assert!(!plain.contains("&quot;Angle&quot;"), "no Angle cell is carried for either shape: {plain}");
    // The control: an angle of 0 by a formula of the shape's own is carried, in the form looked for above.
    let formula = odg_content(&dir, "formula", &[rectangle(), line(), pinned_on_the_rectangle()]);
    assert!(formula.contains("&quot;Angle&quot;"), "the ANGLETOPAR formula is carried: {formula}");
}
