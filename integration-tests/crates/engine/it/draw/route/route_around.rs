//! Connectors that go round the shapes in their way: the second try of the routes an edit makes, the lanes a layout keeps (`route_around/layout.rs`), a shape that
//! stands near a glued end (`route_around/near_end.rs`), how far a route keeps from a shape it goes round (`route_around/clearance.rs`), one that lands on a route (`route_around/landing.rs`) and drawings opened and saved (`route_around/untouched.rs`). What a drag on a large page costs is counted in
//! `draw/sheet/settle.rs`.

mod clearance;
mod landing;
mod layout;
mod near_end;
mod untouched;

use diacraft_doc::{Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{Pose, shape_corners};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::{blank_session, check_session, run};

/// How far a leg is taken in from a box's edge before it counts as inside, as the routing's own test.
const INSET: f64 = 1.0e-6;

type P = (f64, f64);

/// The box of shape `id` on page 1: left, bottom, right, top.
pub(crate) fn box_of(d: &Document, id: u32) -> [f64; 4] {
    let corners = shape_corners(d, 1, id).unwrap();
    let xs = corners.map(|p| p.0);
    let ys = corners.map(|p| p.1);
    let least = |v: [f64; 4]| v.into_iter().fold(f64::INFINITY, f64::min);
    let most = |v: [f64; 4]| v.into_iter().fold(f64::NEG_INFINITY, f64::max);
    [least(xs), least(ys), most(xs), most(ys)]
}

/// Whether the straight piece from `a` to `b` goes into the inside of `bounds`.
pub(crate) fn meets(a: P, b: P, [x0, y0, x1, y1]: [f64; 4]) -> bool {
    let (x0, y0, x1, y1) = (x0 + INSET, y0 + INSET, x1 - INSET, y1 - INSET);
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p, d, lo, hi) in [(a.0, b.0 - a.0, x0, x1), (a.1, b.1 - a.1, y0, y1)] {
        if d.abs() < 1e-300 {
            if p <= lo || p >= hi {
                return false;
            }
            continue;
        }
        let (u, v) = ((lo - p) / d, (hi - p) / d);
        t0 = t0.max(u.min(v));
        t1 = t1.min(u.max(v));
    }
    t0 < t1
}

/// The first piece of `path` that goes into `bounds`.
pub(crate) fn enters(path: &[P], bounds: [f64; 4]) -> Option<(P, P)> {
    path.windows(2).map(|w| (w[0], w[1])).find(|(a, b)| meets(*a, *b, bounds))
}

/// What connector `id` draws on page 1, as straight pieces: its rows, and for a curve the cubic its `NURBSTo` row holds, flattened.
pub(crate) fn drawn(d: &Document, id: u32) -> Vec<P> {
    let res = Resolver::new(d);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let rows = res.effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).unwrap();
    if rows.iter().any(|row| row.row_type.as_deref() == Some("NURBSTo")) {
        return crate::draw::connect::connectors::connect_style::drawn(d, id);
    }
    let pose = Pose {
        pin: (num(d, id, "PinX"), num(d, id, "PinY")),
        loc: (num(d, id, "LocPinX"), num(d, id, "LocPinY")),
        angle: num(d, id, "Angle"),
        flip_x: false,
        flip_y: false,
    };
    let cell = |row: &diacraft_doc::EffectiveRow<'_>, name: &str| {
        row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.clone())
    };
    rows.iter()
        .map(|row| {
            let (x, y) = (cell(row, "X").and_then(|v| v.number()).unwrap(), cell(row, "Y").and_then(|v| v.number()).unwrap());
            pose.up((x, y))
        })
        .collect()
}

/// The box of the label of connector `id` on page 1, as it stands upright: left, bottom, right, top.
pub(crate) fn label_box(d: &Document, id: u32) -> [f64; 4] {
    let block = diacraft_engine::draw::text_block_place(d, 1, id).unwrap();
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let measured = |text: &str| {
        let options = diacraft_calc::EvalOptions { operands: diacraft_calc::OperandMode::Cached, ..diacraft_calc::EvalOptions::default() };
        let done = diacraft_calc::evaluate_text_with(d, &sheet, None, text, &options, &diacraft_calc::Budget::default());
        match done.result {
            diacraft_calc::EvalResult::Value(diacraft_calc::Value::Number(q)) => q.stored,
            other => panic!("{text}: {other:?}"),
        }
    };
    let (w, h) = (measured("TEXTWIDTH(TheText)"), measured("TEXTHEIGHT(TheText,TEXTWIDTH(TheText))"));
    [block.pin.0 - w / 2.0, block.pin.1 - h / 2.0, block.pin.0 + w / 2.0, block.pin.1 + h / 2.0]
}

/// The number cell `cell` of shape `id` on page 1 holds, its own or inherited; 0 for one that holds none.
pub(crate) fn number_or_zero(d: &Document, id: u32, cell: &str) -> f64 {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let found = Resolver::new(d).resolve(&sheet, &diacraft_doc::CellAddr::direct(cell));
    found.and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(0.0)
}

/// Whether two boxes overlap by more than a hair.
pub(crate) fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] - INSET && b[0] < a[2] - INSET && a[1] < b[3] - INSET && b[1] < a[3] - INSET
}

/// Box A at (3, 4) and box B at (9, 4), joined from A's right point to B's left point, and a placeable box between them: its box is (5.25, 3.5) to (6.75, 4.5).
fn walled() -> (Session, u32, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 4.0);
    let wall = drop_shape(&mut s, "legacy.rectangle", 6.0, 4.0);
    run(&mut s, "shape.set_behavior", json!({"ids": [wall], "placement": "route_around"}));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    (s, a, b, c, wall)
}

#[test]
fn a_curved_connector_goes_round_the_shape_in_its_way_and_its_curve_stays_off_it() {
    let (mut s, _, _, c, wall) = walled();
    run(&mut s, "connector.style", json!({"ids": [c], "style": "curved"}));
    let d = doc(&s);
    let curve = drawn(d, c);
    assert!(curve.len() > 2, "a curve: {curve:?}");
    assert!(enters(&curve, box_of(d, wall)).is_none(), "the curve goes into the box: {curve:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_right_angle_route_that_enters_a_shape_with_a_label_puts_the_label_beside_it() {
    let (mut s, _, _, c, wall) = walled();
    run(&mut s, "shape.set_text", json!({"id": c, "text": "the way round"}));
    run(&mut s, "connector.reset", json!({"ids": [c]}));
    let d = doc(&s);
    assert!(enters(&route(d, c), box_of(d, wall)).is_none());
    assert!(!overlap(label_box(d, c), box_of(d, wall)), "the label stands on the shape: {:?} {:?}", label_box(d, c), box_of(d, wall));
}

#[test]
fn a_new_connector_goes_round_the_shape_between_its_ends_and_a_route_of_the_router_can_be_edited_by_hand() {
    let (mut s, _, _, c, wall) = walled();
    let d = doc(&s);
    let way = route(d, c);
    assert!(way.len() > 4 && enters(&way, box_of(d, wall)).is_none(), "{way:?}");
    // The middle leg goes a quarter inch further out.
    let leg = (way.len() - 1) / 2;
    let (a, b) = (way[leg], way[leg + 1]);
    let to = if (a.1 - b.1).abs() < 1e-9 { a.1 + 0.25 * (a.1 - 4.0).signum() } else { a.0 + 0.25 * (a.0 - 6.0).signum() };
    run(&mut s, "connector.edit_path", json!({"id": c, "leg": leg, "to": to}));
    assert_eq!(num(doc(&s), c, "ConFixedCode"), 3.0);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_to_a_shape_walled_in_keeps_its_first_route_and_says_nothing() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 4.0);
    // Four walls round B's box, (8.25, 3.5) to (9.75, 4.5), three quarters of an inch out, meeting at the corners: lower-left corner, width and height.
    let walls = [(7.0, 2.5, 0.25, 3.0), (10.75, 2.5, 0.25, 3.0), (7.0, 5.25, 4.0, 0.25), (7.0, 2.5, 4.0, 0.25)];
    let mut ids = Vec::new();
    for (x, y, width, height) in walls {
        let wall = drop_shape(&mut s, "legacy.rectangle", x + width / 2.0, y + height / 2.0);
        run(&mut s, "shape.resize", json!({"id": wall, "x": x, "y": y, "width": width, "height": height}));
        run(&mut s, "shape.set_behavior", json!({"ids": [wall], "placement": "route_around"}));
        ids.push(wall);
    }
    let answer = run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}}));
    let k = id_of(&answer);
    let d = doc(&s);
    assert!(enters(&route(d, k), box_of(d, ids[0])).is_some(), "no way round: the first route, through the wall: {:?}", route(d, k));
    assert!(answer.get("groups_left").is_none(), "no way is said nothing: {answer}");
}
