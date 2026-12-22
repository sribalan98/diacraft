//! Straight and curved connectors:
//! `connector.style`.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_geom::kurbo::{PathEl, Size, flatten};
use diacraft_geom::{GeomRow, Nurbs, build_paths};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, geometry, id_of, route};
use crate::io::formats::drawiofile::drawio_save_shapes::{reopen, save};
use crate::{Snapshot, blank_session, check_session, run, snapshot};

type P = (f64, f64);

/// A snapshot as the document and its history have it: a call that changes nothing still has its place in the journal.
fn quiet(s: &diacraft_engine::Session) -> Snapshot {
    Snapshot { journal: Vec::new(), ..snapshot(s) }
}

/// The number a connector's cell holds, `None` where nothing sets it.
pub(crate) fn cell(d: &Document, id: u32, name: &str) -> Option<f64> {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(d).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number())
}

pub(crate) fn page_cell(d: &Document, name: &str) -> Option<f64> {
    Resolver::new(d).resolve(&SheetRef::Page(1), &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn near_point(a: P, b: P) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

/// Box A at (3, 4) and box B at (9, 6), joined from A's right point to B's left point: a Z of three legs.
pub(crate) fn z_pair() -> (diacraft_engine::Session, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 6.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    (s, a, b, c)
}

/// The `NURBS(...)` constructor of the connector's `NURBSTo` row.
fn constructor(d: &Document, id: u32) -> String {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let res = Resolver::new(d);
    let rows = res.effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).unwrap();
    let row = rows.iter().find(|r| r.row_type.as_deref() == Some("NURBSTo")).unwrap();
    let cell = row.cells.iter().find(|(n, _)| n.as_str() == "E").and_then(|(_, r)| r.value.cell?.value.as_ref()).unwrap();
    cell.text().to_owned()
}

fn kinds(d: &Document, id: u32) -> Vec<String> {
    geometry(d, id).into_iter().map(|r| r.0).collect()
}

#[test]
fn a_new_connector_is_right_angle_and_a_page_with_no_style_is_right_angle() {
    let (s, _, _, c) = z_pair();
    assert_eq!(kinds(doc(&s), c), ["MoveTo", "LineTo", "LineTo", "LineTo"], "a Z");
    assert_eq!(cell(doc(&s), c, "ShapeRouteStyle"), None, "a connector writes no style cell until one is chosen");
}

#[test]
fn straight_lines_join_the_two_ends_with_one_leg_and_keep_it_when_a_shape_moves() {
    let (mut s, a, b, c) = z_pair();
    let r = run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
    assert_eq!(r, json!({"page": 1, "style": "straight", "styled": 1, "default_changed": false}));
    let d = doc(&s);
    assert_eq!((cell(d, c, "ShapeRouteStyle"), cell(d, c, "ConLineRouteExt")), (Some(2.0), Some(1.0)), "Straight lines");
    assert_eq!(kinds(d, c), ["MoveTo", "LineTo"]);
    assert!(near_point(route(d, c)[0], (3.75, 4.0)) && near_point(route(d, c)[1], (8.25, 6.0)), "{:?}", route(d, c));
    // The shapes move: the connector stays one straight leg between the points it is glued to.
    for (id, dx, dy) in [(b, 1.0, -3.0), (a, -2.0, 1.5), (b, -7.0, 0.5)] {
        run(&mut s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
        let d = doc(&s);
        let r = route(d, c);
        assert_eq!(r.len(), 2, "moved {id} by ({dx}, {dy}): {r:?}");
        assert!(near_point(r[0], (cell(d, c, "BeginX").unwrap(), cell(d, c, "BeginY").unwrap())), "{r:?}");
        assert!(near_point(r[1], (cell(d, c, "EndX").unwrap(), cell(d, c, "EndY").unwrap())), "{r:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The stroke of the connector's rows as the geometry crate draws them: the points of the flattened path.
pub(crate) fn drawn(d: &Document, id: u32) -> Vec<P> {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let res = Resolver::new(d);
    let rows = res.effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).unwrap();
    let mut geom: Vec<GeomRow> = Vec::new();
    for row in &rows {
        let num =
            |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap_or(0.0);
        let text = |name: &str| {
            row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref().map(|v| v.text().to_owned()))
        };
        geom.push(match row.row_type.as_deref().unwrap() {
            "MoveTo" => GeomRow::MoveTo { x: num("X"), y: num("Y") },
            "LineTo" => GeomRow::LineTo { x: num("X"), y: num("Y") },
            "NURBSTo" => GeomRow::NurbsTo {
                x: num("X"),
                y: num("Y"),
                second_last_knot: num("A"),
                last_weight: num("B"),
                first_knot: num("C"),
                first_weight: num("D"),
                nurbs: Some(Nurbs::from_text(&text("E").unwrap()).unwrap()),
            },
            other => panic!("a route of {other} rows"),
        });
    }
    let (width, height) = (cell(d, id, "Width").unwrap(), cell(d, id, "Height").unwrap());
    let built = build_paths(&geom, Size { width, height }).unwrap();
    let pose = diacraft_engine::draw::Pose {
        pin: (cell(d, id, "PinX").unwrap(), cell(d, id, "PinY").unwrap()),
        loc: (cell(d, id, "LocPinX").unwrap(), cell(d, id, "LocPinY").unwrap()),
        angle: cell(d, id, "Angle").unwrap(),
        flip_x: false,
        flip_y: false,
    };
    let mut points = Vec::new();
    flatten(built.stroke.elements().iter().copied(), 0.001, |el| match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => points.push(pose.up((p.x, p.y))),
        _ => {}
    });
    points
}

pub(crate) fn distance_to(points: &[P], target: P) -> f64 {
    points
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let ab = (b.0 - a.0, b.1 - a.1);
            let t = (((target.0 - a.0) * ab.0 + (target.1 - a.1) * ab.1) / (ab.0 * ab.0 + ab.1 * ab.1).max(1e-18)).clamp(0.0, 1.0);
            ((a.0 + ab.0 * t - target.0).powi(2) + (a.1 + ab.1 * t - target.1).powi(2)).sqrt()
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn curved_lines_are_a_spline_from_the_begin_to_the_end_that_leaves_and_arrives_along_the_legs() {
    let (mut s, _, _, c) = z_pair();
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    let d = doc(&s);
    assert_eq!((cell(d, c, "ShapeRouteStyle"), cell(d, c, "ConLineRouteExt")), (Some(1.0), Some(2.0)), "Curved lines");
    assert_eq!(kinds(d, c), ["MoveTo", "NURBSTo"], "A curve is NURBSTo rows");
    assert!(constructor(d, c).contains(",3,1,1,"), "Degree 3, in lengths: {}", constructor(d, c));
    // The Z through (3.75, 4), (6, 4), (6, 6), (8.25, 6): the spline starts and ends there, is level at both ends and passes the middle of the cross leg.
    let curve = drawn(d, c);
    assert!(near_point(curve[0], (3.75, 4.0)) && near_point(*curve.last().unwrap(), (8.25, 6.0)), "{:?} .. {:?}", curve[0], curve.last());
    assert!(distance_to(&curve, (6.0, 5.0)) < 0.01, "the curve passes the middle of the cross leg");
    let (first, last) = (curve[1], curve[curve.len() - 2]);
    assert!((first.1 - 4.0).abs() < 0.01 && first.0 > 3.75, "leaves along the first leg: {first:?}");
    assert!((last.1 - 6.0).abs() < 0.01 && last.0 < 8.25, "arrives along the last leg: {last:?}");
    assert!(curve.iter().all(|p| p.0 >= 3.75 - 1e-6 && p.0 <= 8.25 + 1e-6 && p.1 >= 4.0 - 1e-6 && p.1 <= 6.0 + 1e-6), "inside the box of the route");
    // It follows a shape that moves, and is a curve still.
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.0, "dy": -2.0}));
    let d = doc(&s);
    assert_eq!(kinds(d, c), ["MoveTo", "NURBSTo"], "A straight curved connector is a cubic too");
    let level = drawn(d, c);
    assert!(level.iter().all(|p| (p.1 - 4.0).abs() < 1.0e-6), "and draws the straight line: {level:?}");
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 1.0, "dy": 3.0}));
    assert_eq!(kinds(doc(&s), c), ["MoveTo", "NURBSTo"]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_curve_of_a_route_with_a_detour_is_still_a_clamped_curve_through_its_ends() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 4.0);
    // A's right point to B's right point: a hook round B, five legs.
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 3}})));
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    let d = doc(&s);
    let curve = drawn(d, c);
    assert!(near_point(curve[0], (3.75, 4.0)) && near_point(*curve.last().unwrap(), (9.75, 4.0)), "{:?} .. {:?}", curve[0], curve.last());
    // It rounds the corners of the hook round B (its top is 4.5) and goes round it. The cubic of may clip the corner of the shape it ends on, a long top leg beside a short
    // end leg taking it in by 0.03 in (item 1 accepts that the curve touches), and no deeper.
    let corners = diacraft_engine::draw::shape_corners(d, 1, b).unwrap();
    let (x0, x1) = (corners.iter().map(|p| p.0).fold(f64::INFINITY, f64::min), corners.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max));
    let (y0, y1) = (corners.iter().map(|p| p.1).fold(f64::INFINITY, f64::min), corners.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max));
    let deepest = curve.iter().map(|p| (p.0 - x0).min(x1 - p.0).min(p.1 - y0).min(y1 - p.1)).fold(f64::NEG_INFINITY, f64::max);
    assert!(deepest < 0.05, "the curve goes {deepest} in into B: {curve:?}");
    assert!(curve.iter().any(|p| p.1 > 4.5), "and goes over it");
}

/// A curved connector from A's right point to B's left point, B moved down to the height of A: one straight leg, which is a cubic.
fn level_curve() -> (diacraft_engine::Session, u32, u32) {
    let (mut s, _, b, c) = z_pair();
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": -2.0}));
    assert_eq!(kinds(doc(&s), c), ["MoveTo", "NURBSTo"]);
    (s, b, c)
}

#[test]
fn a_curved_connector_of_one_straight_leg_is_read_as_that_leg() {
    let (mut s, b, c) = level_curve();
    let said = run(&mut s, "connector.path", json!({"id": c}));
    assert_eq!(said["style"], "curved");
    assert_eq!(said["points"].as_array().map(Vec::len), Some(2), "{said}");
    // The three-leg curve has no corners to give.
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": 2.0}));
    assert!(run(&mut s, "connector.path", json!({"id": c}))["points"].is_null());
}

#[test]
fn a_straight_curved_connector_set_never_to_reroute_still_follows_its_shapes() {
    let (mut s, b, c) = level_curve();
    run(&mut s, "connector.reroute", json!({"ids": [c], "mode": "never"}));
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": 1.5}));
    let d = doc(&s);
    let line = drawn(d, c);
    let (begin, end) = ((cell(d, c, "BeginX").unwrap(), cell(d, c, "BeginY").unwrap()), (cell(d, c, "EndX").unwrap(), cell(d, c, "EndY").unwrap()));
    assert!(near_point(line[0], begin) && near_point(*line.last().unwrap(), end), "{line:?} {begin:?} {end:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// The control points of a curved connector's `MoveTo` and `NURBSTo` rows, on the page.
fn control_points_on_page(d: &Document, id: u32) -> Vec<P> {
    let rows = geometry(d, id);
    assert_eq!(rows.len(), 2, "{rows:?}");
    let nurbs = Nurbs::from_text(&constructor(d, id)).unwrap();
    let local: Vec<P> = std::iter::once((rows[0].1, rows[0].2))
        .chain(nurbs.points.iter().map(|p| (p.x, p.y)))
        .chain(std::iter::once((rows[1].1, rows[1].2)))
        .collect();
    let pose = diacraft_engine::draw::Pose {
        pin: (cell(d, id, "PinX").unwrap(), cell(d, id, "PinY").unwrap()),
        loc: (cell(d, id, "LocPinX").unwrap(), cell(d, id, "LocPinY").unwrap()),
        angle: cell(d, id, "Angle").unwrap(),
        flip_x: false,
        flip_y: false,
    };
    local.into_iter().map(|p| pose.up(p)).collect()
}

/// A curved connector set never to reroute keeps its points as a right-angle one does, and draws the cubic of them.
fn fixed_curve_follows(one_bend: bool) {
    let build = |curved: bool| {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
        let (b, point) =
            if one_bend { (drop_shape(&mut s, "legacy.rectangle", 9.0, 7.0), 2) } else { (drop_shape(&mut s, "legacy.rectangle", 9.0, 6.0), 1) };
        let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": point}})));
        if curved {
            run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
        }
        run(&mut s, "connector.reroute", json!({"ids": [c], "mode": "never"}));
        run(&mut s, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": 1.0}));
        (s, c)
    };
    let expected: Vec<P> =
        if one_bend { vec![(3.75, 4.0), (10.0, 4.0), (10.0, 7.5)] } else { vec![(3.75, 4.0), (6.0, 4.0), (6.0, 7.0), (9.25, 7.0)] };
    let (right, rc) = build(false);
    let right_route = route(doc(&right), rc);
    assert!(
        right_route.len() == expected.len() && right_route.iter().zip(&expected).all(|(a, b)| near_point(*a, *b)),
        "the right-angle route: {right_route:?}"
    );
    let (curve, c) = build(true);
    let d = doc(&curve);
    assert_eq!(kinds(d, c), ["MoveTo", "NURBSTo"], "one cubic");
    let nurbs = Nurbs::from_text(&constructor(d, c)).unwrap();
    assert_eq!(nurbs.degree, 3.0, "degree 3");
    let (begin, end) = ((cell(d, c, "BeginX").unwrap(), cell(d, c, "BeginY").unwrap()), (cell(d, c, "EndX").unwrap(), cell(d, c, "EndY").unwrap()));
    assert!(near_point(begin, expected[0]) && near_point(end, *expected.last().unwrap()), "the ends are on the moved shapes: {begin:?} {end:?}");
    let drawn_curve = drawn(d, c);
    assert!(near_point(drawn_curve[0], begin) && near_point(*drawn_curve.last().unwrap(), end), "{:?} .. {:?}", drawn_curve[0], drawn_curve.last());
    let control = control_points_on_page(d, c);
    for corner in &right_route[1..right_route.len() - 1] {
        assert!(control.iter().any(|p| near_point(*p, *corner)), "control points {control:?} do not hold the corner {corner:?}");
    }
    let expected_control = if one_bend {
        let between = |a: P, b: P, share: f64| (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
        let (a, corner, b) = (right_route[0], right_route[1], right_route[2]);
        vec![a, between(a, corner, 0.25), corner, between(corner, b, 0.75), b]
    } else {
        right_route.clone()
    };
    assert!(
        control.len() == expected_control.len() && control.iter().zip(&expected_control).all(|(p, q)| near_point(*p, *q)),
        "the control points are the cubic of the right-angle route's points: {control:?}, expected {expected_control:?}"
    );
    let line = diacraft_engine::draw::curved_line(&right_route);
    assert!(
        line.iter().all(|p| distance_to(&drawn_curve, *p) < 0.01),
        "the curve is the cubic of the right-angle route's points: {drawn_curve:?} {line:?}"
    );
    assert_eq!(check_session(&curve), Ok(()));
}

#[test]
fn a_curved_connector_set_never_with_one_bend_follows_its_shapes_as_a_cubic() {
    fixed_curve_follows(true);
}

#[test]
fn a_curved_connector_set_never_with_two_bends_follows_its_shapes_as_a_cubic() {
    fixed_curve_follows(false);
}

#[test]
fn a_drawio_copy_of_a_curve_holds_the_routes_points_and_not_the_curves_own() {
    let (mut s, _, _) = level_curve();
    let dir = crate::draw::shapes::edit_foreign::Dir::new();
    let path = dir.path("curve.drawio");
    run(&mut s, "file.save_as", json!({"path": path}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("curved=1"), "{text}");
    assert!(!text.contains(r#"as="points""#), "the quarter points are the curve's, not the route's: {text}");
}

/// The waypoints of the one connector of the draw.io file `xml`, as its `mxPoint` elements.
fn waypoints(xml: &str) -> Vec<&str> {
    xml.split(r#"<Array as="points">"#)
        .skip(1)
        .filter_map(|rest| rest.split("</Array>").next())
        .flat_map(|list| list.split("<mxPoint").skip(1))
        .collect()
}

#[test]
fn a_drawio_copy_of_a_curve_of_one_bend_holds_its_corner_and_reopens_through_it() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 7.0);
    // A's right point to B's lower one: a route of one bend.
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 2}})));
    assert_eq!(run(&mut s, "connector.path", json!({"id": c}))["points"].as_array().map(Vec::len), Some(3), "one bend");
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    let (xml, _) = save(doc(&s));
    assert!(xml.contains("curved=1"), "{xml}");
    let corner = waypoints(&xml);
    assert_eq!(corner.len(), 1, "the corner, and no quarter point of its legs: {xml}");
    let (again, _) = save(&reopen(&xml));
    assert!(again.contains("curved=1"), "{again}");
    assert_eq!(waypoints(&again), corner, "opened again, the route goes through the one corner: {again}");
}

#[test]
fn right_angle_takes_a_curved_or_straight_connector_back_to_legs() {
    let (mut s, _, _, c) = z_pair();
    run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    run(&mut s, "connector.style", json!({"style": "right_angle", "ids": [c]}));
    let d = doc(&s);
    assert_eq!((cell(d, c, "ShapeRouteStyle"), cell(d, c, "ConLineRouteExt")), (Some(1.0), Some(1.0)));
    assert_eq!(kinds(d, c), ["MoveTo", "LineTo", "LineTo", "LineTo"]);
}

#[test]
fn the_page_default_is_what_a_new_connector_takes_and_it_routes_nothing_again() {
    let (mut s, a, b, c) = z_pair();
    let r = run(&mut s, "connector.style", json!({"style": "curved"}));
    assert_eq!(r, json!({"page": 1, "style": "curved", "styled": 0, "default_changed": true}));
    let d = doc(&s);
    assert_eq!((page_cell(d, "RouteStyle"), page_cell(d, "LineRouteExt")), (Some(1.0), Some(2.0)));
    assert_eq!(
        kinds(d, c),
        ["MoveTo", "LineTo", "LineTo", "LineTo"],
        "the connector there is has the route it had (the reroute is the window's to ask for)"
    );
    let later = id_of(&run(&mut s, "connector.add", json!({"from": {"id": b, "point": 2}, "to": {"id": a, "point": 0}})));
    assert_eq!(kinds(doc(&s), later).last().map(String::as_str), Some("NURBSTo"), "a new connector takes the page's style");
    // The old one takes it at its next route (the project rule).
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": 1.0}));
    assert_eq!(kinds(doc(&s), c), ["MoveTo", "NURBSTo"]);
    // The same again changes nothing and is no undo step.
    let was = quiet(&s);
    let r = run(&mut s, "connector.style", json!({"style": "curved"}));
    assert_eq!(r["default_changed"], json!(false));
    assert_eq!(quiet(&s), was);
}

#[test]
fn a_connector_with_a_style_of_its_own_ignores_the_page_and_zero_follows_it() {
    let (mut s, _, b, c) = z_pair();
    run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
    run(&mut s, "connector.style", json!({"style": "curved"}));
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": 1.0}));
    assert_eq!(kinds(doc(&s), c), ["MoveTo", "LineTo"], "its own straight wins over the page's curve");
}

#[test]
fn a_style_is_one_undo_step_a_repeat_is_none_and_a_shape_that_is_no_connector_is_refused() {
    let (mut s, a, _, c) = z_pair();
    let was = snapshot(&s);
    run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
    assert_eq!(snapshot(&s).undo_steps, was.undo_steps + 1);
    let once = quiet(&s);
    let r = run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
    assert_eq!(r["styled"], json!(0));
    assert_eq!(quiet(&s), once, "the same style again is no undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), was.document.as_ref().unwrap(), "one undo takes the cells and the route");
    let was = snapshot(&s);
    let e = s.execute("connector.style", &json!({"style": "straight", "ids": [a]})).unwrap_err();
    assert!(e.to_string().contains("not a connector"), "{e}");
    assert_eq!(snapshot(&s), was);
    for bad in [
        json!({"style": "wavy", "ids": [c]}),
        json!({"ids": [c]}),
        json!({"style": "straight", "ids": [999]}),
        json!({"style": "straight", "ids": []}),
    ] {
        let e = s.execute("connector.style", &bad);
        assert!(e.is_err(), "{bad}");
        assert_eq!(snapshot(&s), was, "{bad}");
    }
}
