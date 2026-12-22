//! A shape that stands near a glued end of a connector is gone round, not run through (item 4, items 5 and 8), its mirror at the other end, a shape that
//! touches the end's shape, and a shape that covers both ends.

use diacraft_engine::Session;
use serde_json::json;

use super::{box_of, enters};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, check_session, run, snapshot};

/// The page's clearances: the default, one that reaches C from A's end, and the two the vector names.
const CLEARANCES: [f64; 4] = [0.125, 0.127, 0.1875, 0.25];

/// The bottom of C, 1.5 by 1 in with its middle at y 6.8768.
const C_BOTTOM: f64 = 6.3768;

type P = (f64, f64);

/// A, B, 2 by 1 in at (2.25, 6.5) and (6.25, 6.5), with `PageShapeSplit` 0 and the page's `LineToNodeX` and `LineToNodeY` at `clearance`.
fn pair(clearance: f64) -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "page.set_routing", json!({"split": false, "connector_to_shape": {"x": clearance, "y": clearance}}));
    let boxed = |s: &mut Session, x: f64| {
        let id = drop_shape(s, "legacy.rectangle", x, 6.5);
        run(s, "shape.resize", json!({"id": id, "x": x - 1.0, "y": 6.0, "width": 2.0, "height": 1.0}));
        id
    };
    let (a, b) = (boxed(&mut s, 2.25), boxed(&mut s, 6.25));
    (s, a, b)
}

/// K from A's right connection point to B's left one, straight from (3.25, 6.5) to (5.25, 6.5).
fn join_points(s: &mut Session, a: u32, b: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})))
}

/// The Rectangle C, 1.5 by 1 in, with its middle at (`x`, `y`), set to `placement` (`auto` is the Rectangle as it drops, which is no obstacle).
fn rectangle(s: &mut Session, x: f64, y: f64, placement: &str) -> u32 {
    let c = drop_shape(s, "rectangle", x, y);
    run(s, "shape.resize", json!({"id": c, "x": x - 0.75, "y": y - 0.5, "width": 1.5, "height": 1.0}));
    if placement != "auto" {
        run(s, "shape.set_behavior", json!({"ids": [c], "placement": placement}));
    }
    c
}

/// C at (`x`, 3), clear of K, moved up to y 6.8768.
fn move_up(s: &mut Session, x: f64, placement: &str) -> u32 {
    let c = rectangle(s, x, 3.0, placement);
    run(s, "shape.move", json!({"ids": [c], "dx": 0.0, "dy": 3.8768}));
    c
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

/// Whether `way` is K with four bends below C: its ends where they were, its level leg below C's bottom and no farther from it than the page's clearance, and no leg in C's box.
fn assert_round_below(way: &[P], bounds: [f64; 4], clearance: f64) {
    assert_eq!(way.len(), 6, "clearance {clearance}: four bends below C: {way:?}");
    assert!(near(way[0], (3.25, 6.5)) && near(way[5], (5.25, 6.5)), "clearance {clearance}: the ends where they were: {way:?}");
    for level in [way[2].1, way[3].1] {
        assert!(level < C_BOTTOM && level > C_BOTTOM - clearance - 1e-6, "clearance {clearance}: the level leg under C: {way:?}");
    }
    assert!(enters(way, bounds).is_none(), "clearance {clearance}: no leg in C's box: {way:?}");
}

#[test]
fn place_v11_a_placeable_shape_moved_near_a_glued_end_is_gone_round_in_four_bends() {
    for clearance in CLEARANCES {
        let (mut s, a, b) = pair(clearance);
        let k = join_points(&mut s, a, b);
        let before = route(doc(&s), k);
        assert_eq!(before.len(), 2, "one straight leg: {before:?}");
        let c = move_up(&mut s, 4.1268, "route_around");
        let way = route(doc(&s), k);
        assert_round_below(&way, box_of(doc(&s), c), clearance);
        // The first upright leg stands between A's side and C's, the second between C's and B's.
        assert!(way[1].0 > 3.25 && way[1].0 < 3.3768 && way[4].0 > 4.8768 && way[4].0 < 5.25, "clearance {clearance}: {way:?}");
        assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Move Object"), "clearance {clearance}");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn place_v11_a_shape_that_is_no_obstacle_near_a_glued_end_leaves_the_connector_as_it_was() {
    for clearance in CLEARANCES {
        let (mut s, a, b) = pair(clearance);
        let k = join_points(&mut s, a, b);
        let before = route(doc(&s), k);
        let c = move_up(&mut s, 4.1268, "auto");
        assert_eq!(route(doc(&s), k), before, "clearance {clearance}");
        assert!(enters(&before, box_of(doc(&s), c)).is_some(), "straight through C");
    }
}

/// The mirror: C's right side 0.1268 in from B's.
#[test]
fn a_placeable_shape_near_the_end_the_connector_reaches_is_gone_round_in_four_bends() {
    for clearance in CLEARANCES {
        let (mut s, a, b) = pair(clearance);
        let k = join_points(&mut s, a, b);
        let c = move_up(&mut s, 4.3732, "route_around");
        assert_round_below(&route(doc(&s), k), box_of(doc(&s), c), clearance);
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_new_connector_goes_round_a_placeable_shape_that_stands_near_its_glued_end() {
    for clearance in CLEARANCES {
        let (mut s, a, b) = pair(clearance);
        let c = rectangle(&mut s, 4.1268, 6.8768, "route_around");
        let k = join_points(&mut s, a, b);
        assert_round_below(&route(doc(&s), k), box_of(doc(&s), c), clearance);
    }
}

#[test]
fn a_shape_that_leaves_a_glued_end_straightens_the_connector_again() {
    for clearance in CLEARANCES {
        let (mut s, a, b) = pair(clearance);
        let k = join_points(&mut s, a, b);
        let c = move_up(&mut s, 4.1268, "route_around");
        run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.0, "dy": -3.8768}));
        let way = route(doc(&s), k);
        assert!(way.len() == 2 && near(way[0], (3.25, 6.5)) && near(way[1], (5.25, 6.5)), "clearance {clearance}: {way:?}");
    }
}

/// C against A's side: the way out of A's connection point leads into C at every clearance, so the first route stands and the command says nothing. An end glued to the whole of A
/// leaves by another side instead.
#[test]
fn a_shape_that_touches_the_ends_shape_leaves_a_point_end_its_first_route_and_sends_a_whole_end_round() {
    let (mut s, a, b) = pair(0.125);
    let c = rectangle(&mut s, 4.0, 6.5, "route_around");
    let answer = run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}}));
    let way = route(doc(&s), id_of(&answer));
    assert_eq!(way.len(), 2, "the first route: {way:?}");
    assert!(enters(&way, box_of(doc(&s), c)).is_some());
    assert!(answer.get("groups_left").is_none(), "no way is said nothing: {answer}");

    let (mut s, a, b) = pair(0.125);
    for id in [a, b] {
        run(&mut s, "sheet.delete_section", json!({"id": id, "page": 1, "section": "Connection"}));
    }
    let c = rectangle(&mut s, 4.0, 6.5, "route_around");
    let k = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let way = route(doc(&s), k);
    assert!(way.len() > 2 && enters(&way, box_of(doc(&s), c)).is_none(), "round C from another side: {way:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// A shape whose box holds an end of the connector is still no obstacle: a container round both ends does not send it round.
#[test]
fn a_shape_whose_box_holds_the_ends_is_no_obstacle() {
    for clearance in CLEARANCES {
        let (mut s, a, b) = pair(clearance);
        let held = drop_shape(&mut s, "rectangle", 4.25, 6.5);
        run(&mut s, "shape.resize", json!({"id": held, "x": 0.75, "y": 5.5, "width": 7.0, "height": 2.0}));
        run(&mut s, "shape.set_behavior", json!({"ids": [held], "placement": "route_around"}));
        let k = join_points(&mut s, a, b);
        assert_eq!(route(doc(&s), k).len(), 2, "clearance {clearance}");
    }
}
