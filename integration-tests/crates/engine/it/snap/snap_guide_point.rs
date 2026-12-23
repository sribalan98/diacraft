//! A shape held to a guide by a connection point of its own (vector V21). The settings are the vector's: Guides on and nothing else
//! that pulls (no grid, ruler or dynamic grid), 100 percent zoom (96 screen points to an inch), paper inches, y up. The shape is a rectangle 2 by 1 inch with a connection point
//! of its own at (0.5, 1) of its frame, and the guide is upright at x 4.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, Row, Section, Shape, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::snap::guides::add_guide;
use diacraft_engine::snap::{
    Anchor, Axis, MAX_GUIDES, MAX_LIBRARY_QUERIES, MAX_OWN_POINTS, Query, Rect, SnapPage, SnapSettings, Snapped, Subject, Target, Use, snap,
};
use diacraft_testkit::build::{DocBuilder, PageBuilder};
use serde_json::json;

use crate::draw::shapeops::shapeops::{Build, put};
use crate::snap::snap_container::{page_of, rect};
use crate::{blank_session, check_session, run};

/// A shape `size` with its pin at `pin` and one connection row for each of `points` (in the shape's frame, numbered from 0).
fn with_points(id: u32, size: (f64, f64), pin: (f64, f64), points: &[(f64, f64)]) -> Shape {
    let mut shape = Build::new(id, size.0, size.1).pin(pin.0, pin.1).build();
    let mut section = Section::new("Connection", None);
    for (ix, (x, y)) in points.iter().enumerate() {
        let mut row = Row { ix: Some(u32::try_from(ix).unwrap()), ..Row::default() };
        let inches = |n: f64| Cell::constant(Value::from_text(&format!("{n}"))).with_unit("IN");
        row.cells.insert(CellName::new("X"), inches(*x));
        row.cells.insert(CellName::new("Y"), inches(*y));
        row.cells.insert(CellName::new("DirX"), Cell::constant(Value::from_text("0")));
        row.cells.insert(CellName::new("DirY"), Cell::constant(Value::from_text("1")));
        section.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    shape
}

/// A session where only guides pull.
fn guides_only() -> Session {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    s
}

fn guide(s: &mut Session, orientation: &str, at: f64) -> u32 {
    u32::try_from(run(s, "guide.add", json!({"page": 1, "orientation": orientation, "at": at}))["id"].as_u64().unwrap()).unwrap()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// The value of a cell, found by inheritance.
fn value(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// What a shape holds itself in a cell: the formula's text.
fn formula(s: &Session, id: u32, name: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).and_then(|sh| sh.sheet.cell(name).and_then(|c| c.formula.text().map(str::to_owned)))
}

fn rows_from(s: &Session, id: u32) -> usize {
    s.document().unwrap().page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id).count()
}

/// Where the shape's connection point numbered `n` (from 1) is along x, from its pose and its row's `X`.
fn point_x(s: &Session, id: u32, x_in_frame: f64) -> f64 {
    value(s, id, "PinX") - value(s, id, "LocPinX") + x_in_frame
}

#[test]
fn a_connection_point_lands_on_an_upright_guide_and_the_shape_follows_it() {
    // Dragged so the point is at x 3.97 the rectangle lands with it at 4 (PinX 4.5), and the guide moved to 5 takes PinX to 5.5.
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)])]);
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.53, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["holds"], json!([{"guide": g, "axis": "x", "anchor": "point", "cell": "AlignLeft"}]), "{moved}");
    assert_eq!(moved["snap"]["held"], json!([100]), "{moved}");
    assert!(near(value(&s, 100, "PinX"), 4.5) && near(value(&s, 100, "PinY"), 3.0), "{} {}", value(&s, 100, "PinX"), value(&s, 100, "PinY"));
    let held = formula(&s, 100, "AlignLeft").unwrap();
    assert!(held.starts_with("INTERSECTX(") && held.ends_with("-Connections.X1"), "{held}");
    assert_eq!(formula(&s, 100, "PinX").as_deref(), Some("LocPinX+AlignLeft"));
    assert_eq!(rows_from(&s, 100), 1);
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near(value(&s, 100, "PinX"), 5.5) && near(value(&s, 100, "PinY"), 3.0), "{}", value(&s, 100, "PinX"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_resize_from_the_right_handle_keeps_the_point_on_the_guide() {
    // Made 4 in wide from its right handle, the point stays on the guide (the left side stays where it was, and the point is 0.5 inch from it).
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)])]);
    run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.53, "dy": 0.0, "snap": true}));
    run(&mut s, "shape.resize", json!({"id": 100, "x": 3.5, "y": 2.5, "width": 4.0, "height": 1.0}));
    assert!(near(point_x(&s, 100, 0.5), 4.0), "the point is on the guide: {}", point_x(&s, 100, 0.5));
    assert!(formula(&s, 100, "AlignLeft").is_some_and(|f| f.ends_with("-Connections.X1")), "{:?}", formula(&s, 100, "AlignLeft"));
    assert_eq!(rows_from(&s, 100), 1);
    run(&mut s, "guide.move", json!({"id": g, "at": 6.0}));
    assert!(near(point_x(&s, 100, 0.5), 6.0), "and follows it: {}", point_x(&s, 100, 0.5));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_edge_at_the_distance_of_a_point_holds_the_shape_by_the_edge() {
    // Dragged so its left edge is at 3.97 it is held by the edge as before. A point on the left edge is as near as the edge, and the edge wins at one distance.
    let mut s = guides_only();
    guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.0, 1.0)])]);
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.03, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["holds"][0]["anchor"], json!("low"), "{moved}");
    assert!(formula(&s, 100, "AlignLeft").is_some_and(|f| !f.contains("Connections")), "{:?}", formula(&s, 100, "AlignLeft"));
    assert!(near(value(&s, 100, "PinX"), 5.0), "the left edge is on the guide: {}", value(&s, 100, "PinX"));
}

#[test]
fn of_several_points_the_nearest_to_a_guide_holds_the_shape() {
    // Two points, 1 inch apart: the second is 0.01 from the guide and the first 0.99, so the second is the one the formula names.
    let mut s = guides_only();
    guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0), (1.5, 1.0)])]);
    // The left edge is at 5; the second point at 6.5; a move of -2.51 puts it at 3.99.
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": -2.51, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["holds"][0]["anchor"], json!("point"), "{moved}");
    assert!(formula(&s, 100, "AlignLeft").is_some_and(|f| f.ends_with("-Connections.X2")), "{:?}", formula(&s, 100, "AlignLeft"));
    assert!(near(point_x(&s, 100, 1.5), 4.0), "{}", point_x(&s, 100, 1.5));
}

#[test]
fn a_point_out_of_reach_is_not_pulled_and_a_move_without_snap_releases_the_hold() {
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)])]);
    // The point would be 0.3 inch from the guide: out of the 10 pixels (0.104 inch) the guides pull.
    let moved = run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.2, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["holds"], json!([]), "{moved}");
    assert!(near(value(&s, 100, "PinX"), 4.8), "{}", value(&s, 100, "PinX"));
    // Held, then moved without the snap: a write to the pin breaks the hold.
    run(&mut s, "shape.move", json!({"ids": [100], "dx": -0.33, "dy": 0.0, "snap": true}));
    assert!(near(point_x(&s, 100, 0.5), 4.0), "pulled to {g}: {}", point_x(&s, 100, 0.5));
    assert_eq!(rows_from(&s, 100), 1);
    run(&mut s, "shape.move", json!({"ids": [100], "dx": 0.5, "dy": 0.0}));
    assert_eq!(rows_from(&s, 100), 0, "released");
    assert!(formula(&s, 100, "AlignLeft").is_none_or(|f| !f.contains("Connections")), "{:?}", formula(&s, 100, "AlignLeft"));
}

#[test]
fn a_connector_glued_to_the_point_follows_the_shape_when_the_guide_moves() {
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 4.0);
    put(&mut s, vec![with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)]), Build::new(101, 1.0, 1.0).pin(10.0, 8.0).build()]);
    run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.53, "dy": 0.0, "snap": true}));
    let c = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": 100, "point": 0}, "to": {"id": 101}}))["id"].as_u64().unwrap()).unwrap();
    assert!(near(value(&s, c, "BeginX"), 4.0), "{}", value(&s, c, "BeginX"));
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near(value(&s, c, "BeginX"), 5.0), "the connector's end is on the point: {}", value(&s, c, "BeginX"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_guide_whose_place_is_a_formula_carries_the_shape_held_by_a_point_and_its_connector() {
    // A guide made to follow another shape (its `PinX` reads shape 102's): the shape held to it by a point follows when 102 moves, and the connector glued to the point is routed again.
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 4.0);
    put(
        &mut s,
        vec![
            with_points(100, (2.0, 1.0), (6.0, 3.0), &[(0.5, 1.0)]),
            Build::new(101, 1.0, 1.0).pin(10.0, 8.0).build(),
            Build::new(102, 1.0, 1.0).pin(10.0, 6.0).build(),
        ],
    );
    run(&mut s, "sheet.set_cell", json!({"id": g, "cell": "PinX", "formula": "Sheet.102!PinX-6"}));
    assert!(near(value(&s, g, "PinX"), 4.0), "{}", value(&s, g, "PinX"));
    run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.53, "dy": 0.0, "snap": true}));
    assert_eq!(rows_from(&s, 100), 1);
    let c = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": 100, "point": 0}, "to": {"id": 101}}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.move", json!({"ids": [102], "dx": 1.0, "dy": 0.0}));
    assert!(near(value(&s, g, "PinX"), 5.0), "the guide follows 102: {}", value(&s, g, "PinX"));
    assert!(near(point_x(&s, 100, 0.5), 5.0), "the shape follows the guide: {}", point_x(&s, 100, 0.5));
    assert!(near(value(&s, c, "BeginX"), 5.0), "the connector is routed again: {}", value(&s, c, "BeginX"));
    assert_eq!(check_session(&s), Ok(()));
}

// ---- the pull itself, asked of the snap ---------------------------------------------------------------------------------------------------------------

fn guides_settings() -> SnapSettings {
    let mut s = SnapSettings::none();
    s.snap = true;
    s.guides = true;
    s
}

fn page_with_guides(at: &[f64]) -> Document {
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20")).build();
    for x in at {
        add_guide(&mut doc, 1, Axis::X, *x, 0).unwrap();
    }
    doc
}

fn drag(doc: &Document, r: Rect, own: &[(f64, f64)]) -> Snapped {
    let page = SnapPage::read(doc, 1).unwrap();
    snap(doc, &page, &guides_settings(), &Query { subject: Subject::Box(r), using: Use::Place, moving: &[], zoom: 96.0, own_points: own })
}

#[test]
fn a_point_nearer_than_the_edge_pulls_and_an_edge_as_near_as_a_point_wins() {
    let doc = page_with_guides(&[4.0]);
    let r = Rect { x0: 3.97, y0: 3.0, x1: 4.97, y1: 4.0 };
    // The point is at 3.99, the edge at 3.97: the point is nearer, and the move is 0.01.
    let out = drag(&doc, r, &[(3.99, 3.5)]);
    assert!(near(out.dx, 0.01) && out.hits.iter().any(|h| h.target == Target::Guide && h.anchor == Anchor::Point), "{out:?}");
    // The point at the edge's own distance: the edge wins.
    let out = drag(&doc, r, &[(3.97, 3.5)]);
    assert!(near(out.dx, 0.03) && out.hits.iter().all(|h| h.anchor == Anchor::Low), "{out:?}");
    // Without a point of its own, the edge as before.
    let out = drag(&doc, r, &[]);
    assert!(near(out.dx, 0.03) && out.hits.iter().all(|h| h.anchor == Anchor::Low), "{out:?}");
}

#[test]
fn the_guides_switch_and_the_strength_govern_the_pull_of_a_point() {
    let doc = page_with_guides(&[4.0]);
    let r = Rect { x0: 2.0, y0: 3.0, x1: 3.0, y1: 4.0 };
    let page = SnapPage::read(&doc, 1).unwrap();
    let ask = |s: &SnapSettings| {
        snap(&doc, &page, s, &Query { subject: Subject::Box(r), using: Use::Place, moving: &[], zoom: 96.0, own_points: &[(3.9, 3.5)] })
    };
    assert!(near(ask(&guides_settings()).dx, 0.1));
    let mut off = guides_settings();
    off.guides = false;
    assert!(ask(&off).hits.is_empty());
    let mut weak = guides_settings();
    weak.strength.guides = 5;
    assert!(ask(&weak).hits.is_empty(), "0.1 inch is 9.6 pixels, and the pull is 5");
}

#[test]
fn the_pull_of_the_points_weighs_each_guide_against_each_point_within_the_caps() {
    // The work is counted, never timed: a guide and a point are a pair, at most MAX_GUIDES times MAX_OWN_POINTS of them for each query the snap makes.
    let guides: Vec<f64> = (0..200).map(|i| 1.0 + f64::from(i) * 0.05).collect();
    let doc = page_with_guides(&guides);
    let own: Vec<(f64, f64)> = (0..MAX_OWN_POINTS).map(|i| (3.0 + f64::from(u32::try_from(i).unwrap()) * 0.001, 3.5)).collect();
    let out = drag(&doc, Rect { x0: 3.0, y0: 3.0, x1: 4.0, y1: 4.0 }, &own);
    assert!(out.guide_pairs > 0 && out.guide_pairs <= MAX_LIBRARY_QUERIES * guides.len() * MAX_OWN_POINTS, "{}", out.guide_pairs);
    assert!(out.guide_pairs <= MAX_LIBRARY_QUERIES * MAX_GUIDES * MAX_OWN_POINTS);
}

// ---- a point on a guide and the other kinds, by the strengths ------------------------------------------------------------------------------------

/// A page with a guide at x 4 and a shape 20 of the box `shape`, where nothing else of it lines up with the rectangle of the tests: 2 by 1 inch at (3.47, 3), its connection point at
/// x 3.97, 0.03 inch from the guide.
fn page_with_guide_and_a_shape(shape: (f64, f64, f64, f64)) -> Document {
    let mut doc = page_of(vec![rect(20, shape)]);
    add_guide(&mut doc, 1, Axis::X, 4.0, 0).unwrap();
    doc
}

fn moved(s: &SnapSettings, doc: &Document, own: &[(f64, f64)]) -> Snapped {
    let page = SnapPage::read(doc, 1).unwrap();
    let r = Rect { x0: 3.47, y0: 3.0, x1: 5.47, y1: 4.0 };
    snap(doc, &page, s, &Query { subject: Subject::Box(r), using: Use::Place, moving: &[], zoom: 96.0, own_points: own })
}

/// Guides on, the strengths of the guides, the points and the extensions as told, the handles of shapes and the dynamic grid as told.
fn strengths(guides: u16, points: u16, extensions: u16, handles: bool, dynamic_grid: bool) -> SnapSettings {
    let mut s = guides_settings();
    s.strength.guides = guides;
    s.strength.points = points;
    s.strength.extensions = extensions;
    s.snap_handles = handles;
    s.dynamic_grid = dynamic_grid;
    s
}

#[test]
fn a_corner_in_reach_wins_over_the_pull_of_a_point_to_a_guide_whatever_the_strengths_and_out_of_reach_the_point_lands_on_the_guide() {
    // The rectangle's bottom right corner (5.47, 3) is 0.007 inch from the top left corner of the shape 20, under a pixel, and its connection point is 0.03 from the guide. A corner is a
    // place and goes first wherever it reaches: at the starting strengths, with the guides at 40 against the points' 3, and with the points at 40. Only the points at 0, which pull what
    // lies on them, leave the guide: the point lands on it, as an edge does.
    let doc = page_with_guide_and_a_shape((5.475, 1.0, 7.0, 2.995));
    let own = [(3.97, 3.5)];
    for (guides, points) in [(10, 10), (40, 3), (10, 40)] {
        let out = moved(&strengths(guides, points, 13, true, false), &doc, &own);
        assert!(out.hits.iter().all(|h| h.target == Target::Handle) && near(out.dx, 0.005), "Guides {guides} and Points {points}: {out:?}");
    }
    let out = moved(&strengths(40, 0, 13, true, false), &doc, &own);
    assert!(near(out.dx, 0.03) && near(out.dy, 0.0), "{out:?}");
    assert!(out.hits.iter().any(|h| h.target == Target::Guide && h.anchor == Anchor::Point && h.shape.is_some()), "{out:?}");
}

#[test]
fn a_guide_in_reach_wins_over_an_alignment_line_for_the_pull_of_a_point_whatever_the_strengths_and_out_of_reach_the_line_does() {
    // The rectangle's left side (3.47) is 0.1 inch (9.6 pixels) from the left side of the shape 20 at 3.37, and its point is 0.03 (2.9 pixels) from the guide. A guide stands above an
    // alignment line, and the point lands on the guide wherever it reaches: at the starting strengths, with the extensions at 40, with both moved by one factor and with the guides at 40.
    // Only the guides at 2, which do not reach it, leave the alignment line.
    let doc = page_with_guide_and_a_shape((3.37, 6.0, 4.37, 7.0));
    let own = [(3.97, 3.5)];
    for (guides, extensions) in [(10, 13), (10, 40), (20, 26), (40, 13)] {
        let out = moved(&strengths(guides, 10, extensions, false, true), &doc, &own);
        assert!(
            near(out.dx, 0.03) && out.hits.iter().any(|h| h.target == Target::Guide && h.anchor == Anchor::Point),
            "Guides {guides} and Extensions {extensions}: {out:?}"
        );
    }
    let out = moved(&strengths(2, 10, 13, false, true), &doc, &own);
    assert!(near(out.dx, -0.1) && out.hits.iter().all(|h| h.target == Target::Alignment), "{out:?}");
}

#[test]
fn the_pull_of_a_point_asks_no_query_of_the_library_and_has_no_pair_to_weigh_where_a_place_is_the_answer() {
    // The corner is the page's answer (one query) and the pull of a point asks no query of the library: with the points at 3 the corner reaches and nothing is weighed, and with the
    // points at 0 it does not, the page's query finds no place and the guides and the points are weighed.
    let doc = page_with_guide_and_a_shape((5.475, 1.0, 7.0, 2.995));
    let out = moved(&strengths(40, 3, 13, true, false), &doc, &[(3.97, 3.5)]);
    assert!(out.queries == 1 && out.guide_pairs == 0, "a place is the answer and a place stands above every line: {out:?}");
    let out = moved(&strengths(40, 0, 13, true, false), &doc, &[(3.97, 3.5)]);
    assert!((1..=MAX_LIBRARY_QUERIES).contains(&out.queries), "{out:?}");
    assert!(out.guide_pairs > 0 && out.guide_pairs <= MAX_LIBRARY_QUERIES * MAX_GUIDES * MAX_OWN_POINTS, "{out:?}");
    let out = moved(&strengths(10, 10, 13, true, false), &doc, &[(3.97, 3.5)]);
    assert_eq!(out.queries, 1, "a place is the answer and nothing outranks it: {out:?}");
}

#[test]
fn a_distribution_down_the_page_with_guides_keeps_the_hold_of_a_connection_point_on_an_upright_guide() {
    // The shape 100 is held to the upright guide by its connection point, 0.5 inch from its left side. A distribution down the page with guides makes its hold across the page again
    // with the new ones: by the same point, so that the shape stays where it is and still follows the upright guide.
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 4.0);
    put(
        &mut s,
        vec![
            with_points(100, (2.0, 1.0), (6.0, 1.0), &[(0.5, 1.0)]),
            with_points(101, (2.0, 1.0), (9.0, 3.0), &[(0.5, 1.0)]),
            with_points(102, (2.0, 1.0), (9.0, 7.0), &[(0.5, 1.0)]),
        ],
    );
    run(&mut s, "shape.move", json!({"ids": [100], "dx": -1.53, "dy": 0.0, "snap": true}));
    assert!(formula(&s, 100, "AlignLeft").is_some_and(|f| f.ends_with("-Connections.X1")), "{:?}", formula(&s, 100, "AlignLeft"));
    let done = run(&mut s, "shape.distribute", json!({"ids": [100, 101, 102], "how": "middle", "guides": true}));
    assert_eq!(done["loose"], json!([]), "{done}");
    assert!(near(value(&s, 100, "PinX"), 4.5), "the shape stays where it is across the page: {}", value(&s, 100, "PinX"));
    assert!(formula(&s, 100, "AlignLeft").is_some_and(|f| f.ends_with("-Connections.X1")), "{:?}", formula(&s, 100, "AlignLeft"));
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near(value(&s, 100, "PinX"), 5.5), "and follows the upright guide by its point: {}", value(&s, 100, "PinX"));
    assert_eq!(check_session(&s), Ok(()));
}
