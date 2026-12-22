//! A connector end glued to another connector of a draw.io file keeps its glue (M-OUT-REREAD and
//! M-OUT-BACK, vectors). Every file is built in code and opened with `file.open`, and every drawing saved is read back with the draw.io reader and the engine's finish.

use std::sync::Arc;

use diacraft_calc::{Budget, EvalOptions, recalc_all_with};
use diacraft_doc::{CellAddr, Connect, Document, Owner, Resolver, RowKey, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::Pose;
use diacraft_testkit::build::ShapeBuilder;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{
    attr, boxed, cell as written_cell, flag, key_of, letter, lines, one_page, reopen, save, style_of,
};
use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};

/// The middle of its own path, as the added row of a floating end holds it.
const MIDDLE_X: &str = "PNTX(POINTALONGPATH(Geometry1.Path,0.5))";
const MIDDLE_Y: &str = "PNTY(POINTALONGPATH(Geometry1.Path,0.5))";

const THROUGH: [(f64, f64); 2] = [(200.0, 25.0), (200.0, 125.0)];

// ------------------------------------------------------------------------------------------------------------------------------------------------ the files

pub(crate) fn vtx(id: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"100\" height=\"50\" as=\"geometry\"/></mxCell>"
    )
}

/// A connector from `source` to `target` ("" for none), with what is inside its geometry.
pub(crate) fn edge(id: &str, style: &str, source: &str, target: &str, inside: &str) -> String {
    let ends = format!(
        "{}{}",
        if source.is_empty() { String::new() } else { format!(" source=\"{source}\"") },
        if target.is_empty() { String::new() } else { format!(" target=\"{target}\"") }
    );
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\"{ends}><mxGeometry relative=\"1\" as=\"geometry\">{inside}</mxGeometry></mxCell>"
    )
}

fn point(kind: &str, x: f64, y: f64) -> String {
    format!("<mxPoint x=\"{x}\" y=\"{y}\" as=\"{kind}\"/>")
}

pub(crate) fn way(points: &[(f64, f64)]) -> String {
    let each: String = points.iter().map(|(x, y)| format!("<mxPoint x=\"{x}\" y=\"{y}\"/>")).collect();
    format!("<Array as=\"points\">{each}</Array>")
}

/// A connector from the point `from` to the connector `target`.
fn onto(id: &str, style: &str, target: &str, from: (f64, f64)) -> String {
    edge(id, style, "", target, &point("sourcePoint", from.0, from.1))
}

/// The S and T and the connector E1 between their facing sides, E2 a quarter along E1: ids 1, 2, 3 and 4.
fn v46_cells() -> String {
    format!(
        "{}{}{}{}",
        vtx("s", 0.0, 0.0),
        vtx("t", 300.0, 0.0),
        edge("e1", "exitX=1;exitY=0.5;exitDx=0;exitDy=0;entryX=0;entryY=0.5;entryDx=0;entryDy=0;edgeStyle=none;", "s", "t", ""),
        onto("e2", "entryX=0.25;entryY=0.5;entryDx=0;entryDy=0;", "e1", (200.0, 200.0))
    )
}

/// The S, U and E1 through the waypoints `through`, then E2 with `style` to E1: ids 1, 2, 3 and 4.
fn v47_cells(style: &str, through: &[(f64, f64)]) -> String {
    format!(
        "{}{}{}{}",
        vtx("s", 0.0, 0.0),
        vtx("u", 300.0, 100.0),
        edge("e1", "exitX=1;exitY=0.5;entryX=0;entryY=0.5;edgeStyle=none;rounded=0;", "s", "u", &way(through)),
        onto("e2", style, "e1", (50.0, 300.0))
    )
}

/// A session that has opened the page of `cells`, and the folder it was written in.
pub(crate) fn opened(cells: &str) -> (Session, Dir) {
    let dir = Dir::new();
    let path = dir.write("flow.drawio", mxfile(&[plain_page("Page-1", cells)]).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ reading a drawing

pub(crate) fn doc(s: &Session) -> &Document {
    s.document().expect("a drawing")
}

fn page_of(doc: &Document) -> u32 {
    doc.first_foreground_page().expect("a page").id
}

fn shape(doc: &Document, id: u32) -> Arc<Shape> {
    let at = doc.find_shape(Owner::Page(page_of(doc)), id).unwrap_or_else(|| panic!("no shape {id}"));
    Resolver::new(doc).shape(&at).expect("the shape").clone()
}

pub(crate) fn number(doc: &Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(page_of(doc)), id).unwrap_or_else(|| panic!("no shape {id}"));
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or_else(|| panic!("no number in {cell} of shape {id}"))
}

fn formula(doc: &Document, id: u32, cell: &str) -> String {
    shape(doc, id).sheet.cells.get(cell).and_then(|c| c.formula.text()).unwrap_or_default().to_owned()
}

/// The formulas of the cells `X` and `Y` of each row of the `Connection` section of shape `id`.
fn rows(doc: &Document, id: u32) -> Vec<(String, String)> {
    let shape = shape(doc, id);
    let Some(section) = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection") else { return Vec::new() };
    section
        .rows
        .iter()
        .map(|row| {
            let f = |name: &str| row.cells.get(name).and_then(|c| c.formula.text()).unwrap_or_default().to_owned();
            (f("X"), f("Y"))
        })
        .collect()
}

pub(crate) fn connects_of(doc: &Document, from: u32) -> Vec<Connect> {
    doc.page(page_of(doc)).expect("a page").connects.iter().filter(|c| c.from_sheet == from).cloned().collect()
}

/// The end `which` ("Begin" or "End") of `id` is glued to row `row` of shape `to`, as `connector.add` glues a point.
fn assert_glued(doc: &Document, id: u32, which: &str, to: u32, row: u32) {
    let n = row + 1;
    let found = connects_of(doc, id);
    let cell = format!("{which}X");
    assert!(
        found.iter().any(|c| c.from_cell.as_deref() == Some(cell.as_str()) && c.to_sheet == to && c.to_part == Some(100 + row)),
        "{which} of {id} is not glued to row {row} of {to}: {found:?}"
    );
    let want = format!("PAR(PNT(Sheet.{to}!Connections.X{n},Sheet.{to}!Connections.Y{n}))");
    for name in [format!("{which}X"), format!("{which}Y")] {
        assert_eq!(formula(doc, id, &name), want, "{name} of {id}");
    }
}

/// A place of the model, in inches, of an 11 in page, as the page's px.
fn px(x: f64, y: f64) -> (f64, f64) {
    (x * 100.0, (11.0 - y) * 100.0)
}

fn end_px(doc: &Document, id: u32) -> (f64, f64) {
    px(number(doc, id, "EndX"), number(doc, id, "EndY"))
}

pub(crate) fn near(got: (f64, f64), want: (f64, f64), within: f64, what: &str) {
    assert!((got.0 - want.0).abs() <= within && (got.1 - want.1).abs() <= within, "{what}: {got:?} is not {want:?}");
}

/// The corners of a connector's drawn path on the page, in px: the end of each row of its first `Geometry` section, through its frame.
pub(crate) fn drawn(doc: &Document, id: u32) -> Vec<(f64, f64)> {
    let pose = Pose {
        pin: (number(doc, id, "PinX"), number(doc, id, "PinY")),
        loc: (number(doc, id, "LocPinX"), number(doc, id, "LocPinY")),
        angle: number(doc, id, "Angle"),
        flip_x: false,
        flip_y: false,
    };
    let shape = shape(doc, id);
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").expect("a Geometry section");
    section
        .rows
        .iter()
        .map(|row| {
            let n = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(f64::NAN);
            let at = pose.up((n("X"), n("Y")));
            px(at.0, at.1)
        })
        .collect()
}

/// The hops of a connector's drawn path.
fn arcs(doc: &Document, id: u32) -> usize {
    shape(doc, id)
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .flat_map(|s| &s.rows)
        .filter(|r| r.row_type.as_deref() == Some("ArcTo"))
        .count()
}

/// The point half way along the polyline `points`.
fn middle(points: &[(f64, f64)]) -> (f64, f64) {
    let legs: Vec<f64> = points.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).collect();
    let mut left = legs.iter().sum::<f64>() / 2.0;
    for (w, length) in points.windows(2).zip(legs) {
        if left <= length {
            let t = if length > 0.0 { left / length } else { 0.0 };
            return (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t);
        }
        left -= length;
    }
    *points.last().expect("a point")
}

fn assert_the_evaluators(doc: &Document) {
    let report = recalc_all_with(doc, &Budget::default(), EvalOptions::default());
    assert!(!report.budget_exhausted && !report.memory_exhausted);
    let differed: Vec<String> = report.differed.iter().map(|d| format!("{} {} saved {:?} actual {:?}", d.sheet, d.cell, d.saved, d.actual)).collect();
    assert!(differed.is_empty() && report.unsupported.is_empty(), "a full evaluation changes cells: {differed:#?} {:?}", report.unsupported);
}

/// The id of the shape of the first page that holds a formula in `cell` that starts with `start`: one of a drawing reopened, whose ids are new.
pub(crate) fn ids_in_order(doc: &Document) -> Vec<u32> {
    doc.page(page_of(doc)).expect("a page").shapes.iter().map(|s| s.id).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ open

#[test]
fn v46_the_glue_of_an_end_on_a_connector_follows_a_move_of_the_shape_in_the_same_edit() {
    let (mut s, _dir) = opened(&v46_cells());
    let opened = doc(&s);
    assert_eq!(rows(opened, 3), [("Width*0.25".to_owned(), "Height*0.5".to_owned())]);
    assert_glued(opened, 4, "End", 3, 0);
    near(end_px(opened, 4), (150.0, 25.0), 1e-6, "a quarter along E1");
    near(*drawn(opened, 4).last().unwrap(), end_px(opened, 4), 1e-4, "The path ends at its end");
    assert_the_evaluators(opened);
    let before = snapshot(&s);
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 1.0, "dy": 0.0}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one undo step");
    let moved = doc(&s);
    near(px(number(moved, 3, "EndX"), number(moved, 3, "EndY")), (400.0, 25.0), 1e-4, "E1 follows T");
    near(end_px(moved, 4), (175.0, 25.0), 1e-4, "E2 follows E1: a quarter of its new length");
    near(*drawn(moved, 4).last().unwrap(), end_px(moved, 4), 1e-4, "a straight E2 draws to its end");
    run(&mut s, "edit.undo", json!({}));
    near(end_px(doc(&s), 4), (150.0, 25.0), 1e-4, "undo");
}

#[test]
fn a_native_file_and_a_vsdx_keep_the_glue_of_an_end_on_a_connector() {
    let (mut s, dir) = opened(&v46_cells());
    for name in ["kept.diacraft", "kept.vsdx"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        let back = doc(&again);
        assert_eq!(rows(back, 3), [("Width*0.25".to_owned(), "Height*0.5".to_owned())], "{name}");
        assert_glued(back, 4, "End", 3, 0);
        near(end_px(back, 4), (150.0, 25.0), 1e-4, name);
        run(&mut again, "shape.move", json!({"ids": [2], "dx": 1.0, "dy": 0.0}));
        near(end_px(doc(&again), 4), (175.0, 25.0), 1e-4, name);
    }
}

#[test]
fn v47_a_floating_end_stays_at_the_middle_when_the_connector_is_routed_again() {
    // A bent E1, so that the route a reset gives has another middle: from (100, 25) by (150, 25) and (150, 125) to (300, 125).
    let (mut s, _dir) = opened(&v47_cells("", &[(150.0, 25.0), (150.0, 125.0)]));
    let opened = doc(&s);
    assert_eq!(rows(opened, 3), [(MIDDLE_X.to_owned(), MIDDLE_Y.to_owned())]);
    assert_glued(opened, 4, "End", 3, 0);
    near(end_px(opened, 4), (150.0, 125.0), 1e-4, "half of the 300 px");
    assert_the_evaluators(opened);
    run(&mut s, "connector.reset", json!({"ids": [3]}));
    let reset = doc(&s);
    let path = drawn(reset, 3);
    assert!(path.len() == 2, "a straight connector reset is a straight line: {path:?}");
    near(end_px(reset, 4), middle(&path), 0.5, "at the new path's middle");
    near(end_px(reset, 4), (200.0, 75.0), 0.5, "the middle of the straight line");
    near(*drawn(reset, 4).last().unwrap(), end_px(reset, 4), 1e-4, "The path ends at its end");
}

#[test]
fn the_open_routes_a_connector_after_the_connector_it_is_on() {
    // E2 is written before a change is a right-angle connector with no waypoint, which the open routes. E2 floats on it, straight.
    let cells = format!(
        "{}{}{}{}",
        vtx("s", 0.0, 0.0),
        vtx("u", 300.0, 200.0),
        onto("e2", "", "e1", (50.0, 400.0)),
        edge("e1", "edgeStyle=orthogonalEdgeStyle;rounded=0;", "s", "u", "")
    );
    let (s, _dir) = opened(&cells);
    let opened = doc(&s);
    let route = drawn(opened, 4);
    assert!(route.len() > 2, "E1 was routed at right angles: {route:?}");
    assert_eq!(arcs(opened, 4), 0, "no hop over the connector that ends on it");
    assert_glued(opened, 3, "End", 4, 0);
    near(end_px(opened, 3), middle(&route), 0.01, "E2 ends at the middle of the routed E1");
    near(*drawn(opened, 3).last().unwrap(), end_px(opened, 3), 0.01, "The path ends at its end");
    assert_the_evaluators(opened);
}

#[test]
fn the_open_routes_a_chain_of_connectors_from_its_far_end() {
    // E4 on E2 on E1, each right-angle with no waypoint, written in that order: each is routed once its target has its route.
    let ortho = "edgeStyle=orthogonalEdgeStyle;rounded=0;";
    let cells = format!(
        "{}{}{}{}{}{}",
        vtx("s", 0.0, 0.0),
        vtx("u", 300.0, 200.0),
        vtx("v", 0.0, 400.0),
        onto("e4", ortho, "e2", (500.0, 600.0)),
        edge("e2", ortho, "v", "e1", ""),
        edge("e1", ortho, "s", "u", "")
    );
    let (s, _dir) = opened(&cells);
    let opened = doc(&s);
    for (id, target) in [(4, 5), (5, 6)] {
        assert_glued(opened, id, "End", target, 0);
        near(end_px(opened, id), middle(&drawn(opened, target)), 0.01, "at the middle of its target's route");
        near(*drawn(opened, id).last().unwrap(), end_px(opened, id), 0.01, "its path ends at its end");
        assert_eq!(arcs(opened, target), 0, "no hop over the connector that ends on it");
        for w in drawn(opened, id).windows(2) {
            assert!((w[0].0 - w[1].0).abs() < 0.01 || (w[0].1 - w[1].1).abs() < 0.01, "right angles: {:?}", drawn(opened, id));
        }
    }
    assert_the_evaluators(opened);
}

#[test]
fn a_connector_with_waypoints_on_a_routed_connector_keeps_them_on_the_page() {
    let cells = format!(
        "{}{}{}{}",
        vtx("s", 0.0, 0.0),
        vtx("u", 300.0, 200.0),
        edge("e1", "edgeStyle=orthogonalEdgeStyle;rounded=0;", "s", "u", ""),
        edge("e2", "rounded=0;", "", "e1", &format!("{}{}", point("sourcePoint", 500.0, 500.0), way(&[(500.0, 350.0)])))
    );
    let (s, _dir) = opened(&cells);
    let opened = doc(&s);
    let path = drawn(opened, 4);
    assert!(path.iter().any(|p| (p.0 - 500.0).abs() < 0.01 && (p.1 - 350.0).abs() < 0.01), "the waypoint stays where the file has it: {path:?}");
    near(end_px(opened, 4), middle(&drawn(opened, 3)), 0.01, "E2 ends at the middle of the routed E1");
    near(*path.last().unwrap(), end_px(opened, 4), 0.01, "The path ends at its end");
    assert_the_evaluators(opened);
}

/// A right-angle connector on a connector: after a move of a shape the target connects, its end follows by its formulas, and its legs follow in the same edit, routed after the
/// connector it is on (the follower pass).
#[test]
fn a_right_angle_connector_on_a_connector_is_routed_again_when_its_target_moves() {
    let ortho = "edgeStyle=orthogonalEdgeStyle;rounded=0;";
    let cells =
        format!("{}{}{}{}", vtx("s", 0.0, 0.0), vtx("u", 300.0, 200.0), edge("e1", ortho, "s", "u", ""), onto("e2", ortho, "e1", (50.0, 400.0)));
    let (mut s, _dir) = opened(&cells);
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 1.5, "dy": 1.0}));
    let moved = doc(&s);
    let path = drawn(moved, 4);
    near(*path.last().unwrap(), end_px(moved, 4), 0.01, "The path ends at its end");
    for w in path.windows(2) {
        assert!((w[0].0 - w[1].0).abs() < 0.01 || (w[0].1 - w[1].1).abs() < 0.01, "right angles: {path:?}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ save

#[test]
fn v49_glue_to_a_point_of_a_line_is_written_and_read_back_as_glue_to_a_point() {
    // L from (1, 10) to (5, 10) with a point at a quarter, and C from a rectangle to that point, on an 11 in page.
    let line = |id: u32, y: f64| -> ShapeBuilder {
        ShapeBuilder::new(id)
            .cell("BeginX", "1")
            .cell("BeginY", &y.to_string())
            .cell("EndX", "5")
            .cell("EndY", &y.to_string())
            .cell("Width", "4")
            .cell("Height", "0")
            .cell("PinX", "3")
            .cell("PinY", &y.to_string())
            .cell("LocPinX", "2")
            .cell("LocPinY", "0")
            .cell("ObjType", "2")
            .cell("LinePattern", "1")
    };
    let l = flag(lines(line(1, 10.0), 0, &[(0.0, 0.0), (4.0, 0.0)]), 0, "NoFill").row_cell("Connection", None, RowKey::Ix(0), "X", "1").row_cell(
        "Connection",
        None,
        RowKey::Ix(0),
        "Y",
        "0",
    );
    let rectangle =
        boxed(2, 6.0, 7.0, 1.0, 1.0).row_cell("Connection", None, RowKey::Ix(0), "X", "0.5").row_cell("Connection", None, RowKey::Ix(0), "Y", "1");
    let c = flag(lines(line(3, 7.5), 0, &[(0.0, 0.0), (4.0, 0.0)]), 0, "NoFill").cell("BeginX", "6").cell("EndX", "2").cell("EndY", "10");
    let mut doc = one_page(letter().shape(l).shape(rectangle).shape(c));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.connects = diacraft_doc::Connects::from_vec(vec![
        Connect {
            from_sheet: 3,
            from_cell: Some("BeginX".into()),
            from_part: Some(9),
            to_sheet: 2,
            to_cell: Some("Connections.X1".into()),
            to_part: Some(100),
            ..Connect::default()
        },
        Connect {
            from_sheet: 3,
            from_cell: Some("EndX".into()),
            from_part: Some(12),
            to_sheet: 1,
            to_cell: Some("Connections.X1".into()),
            to_part: Some(100),
            ..Connect::default()
        },
    ]);
    let (xml, _) = save(&doc);
    assert!(attr(written_cell(&xml, "s1"), "edge").is_some(), "L is an edge: {}", written_cell(&xml, "s1"));
    assert_eq!(attr(written_cell(&xml, "s3"), "target").as_deref(), Some("s1"));
    assert_eq!((key_of(&xml, "s3", "entryX"), key_of(&xml, "s3", "entryY")), (Some("0.25".into()), Some("0".into())), "{}", style_of(&xml, "s3"));
    let back = reopen(&xml);
    let ids = ids_in_order(&back);
    let (l, c) = (ids[0], ids[2]);
    assert_eq!(rows(&back, l), [("Width*0.25".to_owned(), "Height*0.5".to_owned())]);
    assert_glued(&back, c, "End", l, 0);
    near((number(&back, c, "EndX"), number(&back, c, "EndY")), (2.0, 10.0), 1e-6, "at (2, 10) in");
}

/// A cause and effect drawing whose primary cause's arrowhead is held on the effect's line, level, at the share `0.4`. → the session, the effect and the cause.
fn cause_on_effect() -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "cause-effect"}));
    let drop = |s: &mut Session, master: &str, x: f64, y: f64| {
        let answer = run(s, "shape.drop", json!({"master": master, "stencil": "cause-effect", "page": 1, "x": x, "y": y}));
        u32::try_from(answer["id"].as_u64().expect("an id")).expect("a shape id")
    };
    let effect = drop(&mut s, "cause-effect.effect", 4.0, 5.0);
    let cause = drop(&mut s, "cause-effect.primary-cause-1", 3.0, 6.0);
    let (begin, end) = (number(doc(&s), effect, "BeginX"), number(doc(&s), effect, "EndX"));
    assert!((number(doc(&s), effect, "BeginY") - number(doc(&s), effect, "EndY")).abs() < 1e-9 && end > begin, "level, left to right");
    let target = begin + 0.4 * (end - begin);
    let dx = target - number(doc(&s), cause, "EndX");
    run(&mut s, "shape.move", json!({"ids": [cause], "dx": dx, "dy": 0.0}));
    run(&mut s, "connector.reconnect", json!({"id": cause, "end": "end", "target": {"id": effect}}));
    assert!(formula(doc(&s), cause, "EndX").starts_with(&format!("Sheet.{effect}!BeginX+")), "held");
    (s, effect, cause)
}

#[test]
fn v49_an_end_held_on_a_line_by_line_glue_is_written_as_glue_and_read_back_as_glue_to_a_point() {
    let (s, effect, cause) = cause_on_effect();
    let place = (number(doc(&s), cause, "EndX"), number(doc(&s), cause, "EndY"));
    let (xml, saved) = save(doc(&s));
    let id = format!("s{cause}");
    assert_eq!(attr(written_cell(&xml, &id), "target"), Some(format!("s{effect}")), "{}", written_cell(&xml, &id));
    let keys: Vec<Option<String>> = ["entryX", "entryY", "entryDx", "entryDy", "entryPerimeter"].iter().map(|k| key_of(&xml, &id, k)).collect();
    assert_eq!(keys, [Some("0.4".into()), Some("0".into()), Some("0".into()), Some("0".into()), Some("0".into())], "{}", style_of(&xml, &id));
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_glue_dropped"), "{:?}", saved.written.notes);
    let back = reopen(&xml);
    // The reopened shapes keep their order; the cause's arrowhead is glued by point glue to a row of the effect at the same place.
    let ids = ids_in_order(&back);
    let order = ids_in_order(doc(&s));
    let again = |id: u32| ids[order.iter().position(|i| *i == id).expect("on the page")];
    let (effect, cause) = (again(effect), again(cause));
    let connects = connects_of(&back, cause);
    assert!(
        connects.iter().any(|c| c.from_cell.as_deref() == Some("EndX") && c.to_sheet == effect && c.to_part.is_some_and(|p| p >= 100)),
        "{connects:?}"
    );
    near((number(&back, cause, "EndX"), number(&back, cause, "EndY")), place, 0.01, "at the same place within 0.01 in");
}

#[test]
fn a_formula_of_an_end_that_is_not_line_glue_is_written_as_its_value() {
    let (mut s, effect, cause) = cause_on_effect();
    // The same shape of formula but with a share that is no constant is the person's own: written as the value it has.
    let own = format!("Sheet.{effect}!BeginX+(Sheet.{effect}!EndX-Sheet.{effect}!BeginX)*0.4+0");
    run(&mut s, "sheet.set_cell", json!({"id": cause, "page": 1, "cell": "EndX", "formula": own}));
    let (xml, _) = save(doc(&s));
    let id = format!("s{cause}");
    assert_eq!(attr(written_cell(&xml, &id), "target"), None, "{}", written_cell(&xml, &id));
    assert_eq!(key_of(&xml, &id, "entryX"), None);
}

#[test]
fn v50_a_floating_end_on_a_connector_is_written_floating_on_it_again() {
    let (mut s, dir) = opened(&v47_cells("", &THROUGH));
    let floating = |xml: &str, what: &str| {
        assert_eq!(attr(written_cell(xml, "s4"), "target").as_deref(), Some("s3"), "{what}: {}", written_cell(xml, "s4"));
        for key in ["entryX", "entryY", "entryDx", "entryDy", "entryPerimeter"] {
            assert_eq!(key_of(xml, "s4", key), None, "{what} {key}: {}", style_of(xml, "s4"));
        }
    };
    let (xml, saved) = save(doc(&s));
    floating(&xml, "from the open");
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_glue_dropped"), "{:?}", saved.written.notes);
    // Through a VSDX file, whose formulas are the same.
    let path = dir.path("kept.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    floating(&save(doc(&again)).0, "from the VSDX");
    // Opened again, the end floats on the middle of E1 again.
    let back = reopen(&xml);
    let ids = ids_in_order(&back);
    assert_eq!(rows(&back, ids[2]), [(MIDDLE_X.to_owned(), MIDDLE_Y.to_owned())]);
    assert_glued(&back, ids[3], "End", ids[2], 0);
}

#[test]
fn a_fixed_end_on_a_connector_is_written_at_its_shares_of_the_box_of_the_connectors_points() {
    let (s, _dir) = opened(&v47_cells("entryX=0.25;entryY=0;", &THROUGH));
    let (xml, _) = save(doc(&s));
    assert_eq!(attr(written_cell(&xml, "s4"), "target").as_deref(), Some("s3"));
    assert_eq!((key_of(&xml, "s4", "entryX"), key_of(&xml, "s4", "entryY")), (Some("0.25".into()), Some("0".into())), "{}", style_of(&xml, "s4"));
    let back = reopen(&xml);
    let ids = ids_in_order(&back);
    near(px(number(&back, ids[3], "EndX"), number(&back, ids[3], "EndY")), (150.0, 25.0), 1e-3, "where it was");
}

#[test]
fn an_odf_drawing_saved_from_an_open_with_glue_on_a_connector_is_written() {
    let (mut s, dir) = opened(&v46_cells());
    let path = dir.path("kept.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    near(end_px(doc(&again), ids_in_order(doc(&again))[3]), (150.0, 25.0), 0.5, "the end is where it was");
}
