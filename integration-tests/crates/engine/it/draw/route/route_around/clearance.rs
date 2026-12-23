//! The distance a connector keeps from a shape it goes round: half of the page's space between shapes (`AvenueSize`), whatever the connector to shape
//! distance (`LineToNode`) is, and less where the room between the shapes is too narrow for it; a route already saved is left as it is.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::{box_of, enters};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, check_session, run};

/// The lower edge of the wide C of the narrow rooms: 1.5 by 1 in with its middle at (4.1268, 6.8768), which stands 0.1268 in from the right side of A.
const NARROW_BOTTOM: f64 = 6.3768;

type P = (f64, f64);

/// A and B, 2 by 1 in at (2.25, 6.5) and (6.25, 6.5), on a new drawing's page (`AvenueSize` 0.375 in, `LineToNode` 0.125 in) with `between` and `node` written to it when given, and
/// the page's splitting off.
fn pair(between: Option<f64>, node: Option<f64>) -> (Session, u32, u32) {
    let mut s = blank_session();
    let mut cells = json!({"split": false});
    if let Some(v) = between {
        cells["between_shapes"] = json!({"x": v, "y": v});
    }
    if let Some(v) = node {
        cells["connector_to_shape"] = json!({"x": v, "y": v});
    }
    run(&mut s, "page.set_routing", cells);
    let boxed = |s: &mut Session, x: f64| {
        let id = drop_shape(s, "legacy.rectangle", x, 6.5);
        run(s, "shape.resize", json!({"id": id, "x": x - 1.0, "y": 6.0, "width": 2.0, "height": 1.0}));
        id
    };
    let (a, b) = (boxed(&mut s, 2.25), boxed(&mut s, 6.25));
    (s, a, b)
}

/// K from A's right connection point to B's left one.
fn join(s: &mut Session, a: u32, b: u32) -> Value {
    run(s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}}))
}

/// A placeable rectangle `width` by 1 in with its middle at (`x`, `y`).
fn block(s: &mut Session, x: f64, y: f64, width: f64) -> u32 {
    let c = drop_shape(s, "rectangle", x, y);
    run(s, "shape.resize", json!({"id": c, "x": x - width / 2.0, "y": y - 0.5, "width": width, "height": 1.0}));
    run(s, "shape.set_behavior", json!({"ids": [c], "placement": "route_around"}));
    c
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// How far the level leg of `way` (four bends, its middle two points) lies from the band `bottom` to `top` of the shape it goes round, over it or under it.
fn level_gap(way: &[P], bottom: f64, top: f64) -> f64 {
    assert_eq!(way.len(), 6, "four bends: {way:?}");
    assert!(near(way[2].1, way[3].1), "one level leg: {way:?}");
    let y = way[2].1;
    if y > top { y - top } else { bottom - y }
}

/// K goes round a block of 0.5 by 1 in in the middle of the line, `gap` from it, over it or under it.
fn assert_round_the_block(between: Option<f64>, node: Option<f64>, gap: f64) {
    let (mut s, a, b) = pair(between, node);
    let c = block(&mut s, 4.25, 6.5, 0.5);
    let k = id_of(&join(&mut s, a, b));
    let way = route(doc(&s), k);
    let got = level_gap(&way, 6.0, 7.0);
    assert!(near(got, gap), "{between:?} {node:?}: the leg is {got} from the shape, wanted {gap}: {way:?}");
    assert!(enters(&way, box_of(doc(&s), c)).is_none(), "no leg in the shape: {way:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn on_a_basic_page_a_connector_keeps_half_of_the_space_between_shapes_from_a_shape() {
    // A new drawing: `AvenueSize` 0.375 in, so 0.1875 in, and not the 0.125 in of `LineToNode`.
    assert_round_the_block(None, None, 0.1875);
}

#[test]
fn on_a_flowchart_page_a_connector_keeps_a_quarter_inch_from_a_shape() {
    // The flowchart's page: `AvenueSize` 0.5 in, `LineToNode` as it was, 0.125 in.
    assert_round_the_block(Some(0.5), None, 0.25);
}

#[test]
fn a_connector_to_shape_distance_larger_than_half_the_space_does_not_widen_the_detour() {
    assert_round_the_block(None, Some(0.5), 0.1875);
    assert_round_the_block(Some(0.5), Some(0.375), 0.25);
}

#[test]
fn a_connector_to_shape_distance_smaller_than_half_the_space_does_not_bring_it_nearer() {
    assert_round_the_block(None, Some(0.0625), 0.1875);
}

/// C is 1.5 by 1 in, its box from x 3.3768 to 4.8768 and its lower edge 0.1232 in below the level of K: 0.1268 in from A's right side and from B's left one.
fn narrow(between: Option<f64>, node: Option<f64>) -> (Session, Vec<P>) {
    let (mut s, a, b) = pair(between, node);
    let c = block(&mut s, 4.1268, 6.8768, 1.5);
    let k = id_of(&join(&mut s, a, b));
    let way = route(doc(&s), k);
    assert!(enters(&way, box_of(doc(&s), c)).is_none(), "no leg in C: {way:?}");
    (s, way)
}

#[test]
fn a_room_too_narrow_for_half_of_the_space_is_passed_at_a_smaller_distance() {
    // The room of 0.1268 in leaves 0.1875 in, a full distance, no room: half of it, 0.09375 in, does.
    let (s, way) = narrow(None, None);
    assert!(near(level_gap(&way, NARROW_BOTTOM, NARROW_BOTTOM + 1.0), 0.09375), "{way:?}");
    assert!(way[1].0 > 3.25 && way[1].0 < 3.3768 && way[4].0 > 4.8768 && way[4].0 < 5.25, "the upright legs stand beside C: {way:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_room_too_narrow_for_half_of_that_is_passed_at_a_quarter_of_it() {
    // `AvenueSize` 1 in: 0.5 in, then 0.25 in, both more than the room; a quarter of the full distance, 0.125 in, is not.
    let (_, way) = narrow(Some(1.0), None);
    assert!(near(level_gap(&way, NARROW_BOTTOM, NARROW_BOTTOM + 1.0), 0.125), "{way:?}");
}

#[test]
fn a_room_too_narrow_for_the_half_clearance_is_passed_at_the_quarter_whatever_the_connector_to_shape_distance() {
    // `AvenueSize` 1 in: 0.5 in, then 0.25 in, both more than the room; the quarter of the full distance, 0.125 in, fits even with `LineToNode` 1 in.
    let (_, way) = narrow(Some(1.0), Some(1.0));
    assert!(near(level_gap(&way, NARROW_BOTTOM, NARROW_BOTTOM + 1.0), 0.125), "{way:?}");
}

#[test]
fn a_route_already_saved_stays_as_it_is_until_a_shape_moves_it() {
    let (mut s, a, b) = pair(None, None);
    let c = block(&mut s, 4.25, 6.5, 0.5);
    let k = id_of(&join(&mut s, a, b));
    let saved = route(doc(&s), k);
    assert!(near(level_gap(&saved, 6.0, 7.0), 0.1875));
    run(&mut s, "page.set_routing", json!({"between_shapes": {"x": 0.5, "y": 0.5}}));
    assert_eq!(route(doc(&s), k), saved, "a new space between shapes routes nothing");
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.0625, "dy": 0.0}));
    assert!(near(level_gap(&route(doc(&s), k), 6.0, 7.0), 0.25), "the connector is routed again at the new distance");
    assert_eq!(check_session(&s), Ok(()));
}
