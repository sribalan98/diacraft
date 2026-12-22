//! A shape that lands on a connector's route, or leaves it (the cause C, item 2), with
//! DiaCraft's own Basic Shapes Rectangle, which holds no `ObjType` (item 1) and so is no obstacle until it is made placeable or a connector is glued to it.

use diacraft_engine::Session;
use serde_json::json;

use super::{box_of, enters, number_or_zero};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, check_session, run};

type P = (f64, f64);

fn rows(s: &Session, k: u32) -> Vec<P> {
    route(doc(s), k)
}

fn setting(s: &mut Session, k: u32, mode: &str) {
    run(s, "connector.reroute", json!({"ids": [k], "mode": mode}));
}

/// The page: `PageShapeSplit` 0, two boxes joined by K with one level leg along y = 4, and a Rectangle A at (4, 7), clear of it, set to `placement`.
fn page(placement: &str) -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "page.set_routing", json!({"split": false}));
    let p = drop_shape(&mut s, "legacy.rectangle", 1.0, 4.0);
    let q = drop_shape(&mut s, "legacy.rectangle", 9.0, 4.0);
    let k = id_of(&run(&mut s, "connector.add", json!({"from": {"id": p, "point": 3}, "to": {"id": q, "point": 1}})));
    let a = drop_shape(&mut s, "rectangle", 4.0, 7.0);
    if placement != "auto" {
        run(&mut s, "shape.set_behavior", json!({"ids": [a], "placement": placement}));
    }
    (s, k, a)
}

#[test]
fn v10_a_placeable_shape_moved_across_a_leg_sends_a_connector_set_freely_or_as_needed_round_it() {
    for (mode, goes_round) in [("freely", true), ("as_needed", true), ("on_crossover", false), ("never", false)] {
        let (mut s, k, a) = page("route_around");
        setting(&mut s, k, mode);
        let before = rows(&s, k);
        run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": -3.0}));
        let now = rows(&s, k);
        if goes_round {
            assert!(enters(&now, box_of(doc(&s), a)).is_none(), "{mode}: {now:?}");
        } else {
            assert_eq!(now, before, "{mode}: its rows as they were");
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn v10_a_shape_that_is_no_obstacle_moved_across_a_leg_leaves_the_connector_as_it_is() {
    // `auto` is the Rectangle as it drops: no `ObjType`, and nothing glued to it.
    for placement in ["none", "auto"] {
        let (mut s, k, a) = page(placement);
        let before = rows(&s, k);
        run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": -3.0}));
        assert_eq!(rows(&s, k), before, "{placement}");
    }
}

#[test]
fn v11_a_shape_already_across_a_leg_moved_along_it_leaves_the_connector_as_it_is() {
    let (mut s, k, a) = page("route_around");
    setting(&mut s, k, "never");
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": -3.0}));
    setting(&mut s, k, "freely");
    let before = rows(&s, k);
    assert!(enters(&before, box_of(doc(&s), a)).is_some(), "the leg through A, as a file may save it");
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.1, "dy": 0.0}));
    assert_eq!(rows(&s, k), before, "A's box met the leg before the edit");
}

#[test]
fn v12_dynamics_off_and_a_locked_layer_leave_the_connector_and_reset_routes_it() {
    let (mut s, k, a) = page("route_around");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "DynamicsOff", "formula": "1"}));
    let before = rows(&s, k);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": -3.0}));
    assert_eq!(rows(&s, k), before);
    run(&mut s, "connector.reset", json!({"ids": [k]}));
    assert!(enters(&rows(&s, k), box_of(doc(&s), a)).is_none(), "a command about the connector routes it");

    let (mut s, k, a) = page("route_around");
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [k], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    let before = rows(&s, k);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": -3.0}));
    assert_eq!(rows(&s, k), before, "a connector on a locked layer");
}

#[test]
fn v15_a_shape_made_placeable_where_it_lies_asks_nothing_and_its_next_move_does() {
    let (mut s, k, a) = page("none");
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": -3.0}));
    let before = rows(&s, k);
    assert!(enters(&before, box_of(doc(&s), a)).is_some());
    run(&mut s, "shape.set_behavior", json!({"ids": [a], "placement": "route_around"}));
    assert_eq!(rows(&s, k), before, "the setting routes nothing");
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.1, "dy": 0.0}));
    assert!(enters(&rows(&s, k), box_of(doc(&s), a)).is_none(), "the next move sends K round A");
}

/// The page: K1 level between two boxes, K2 upright between two others, crossing where C lands; `split` sets `PageShapeSplit`.
fn crossing(split: bool) -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "page.set_routing", json!({"split": split}));
    let a = drop_shape(&mut s, "legacy.rectangle", 2.25, 6.5);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.25, 6.5);
    let k1 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    let top = drop_shape(&mut s, "legacy.rectangle", 4.6, 9.0);
    let bottom = drop_shape(&mut s, "legacy.rectangle", 4.6, 4.0);
    let k2 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": top, "point": 0}, "to": {"id": bottom, "point": 2}})));
    (s, k1, k2)
}

/// A placeable box C dropped with its middle at (4.25, 6.5): a Basic Flowchart Process, whose master holds `ObjType` 1.
fn drop_placeable(s: &mut Session) -> serde_json::Value {
    run(s, "shape.drop", json!({"master": "process", "stencil": "flowchart", "page": 1, "x": 4.25, "y": 6.5}))
}

#[test]
fn v18_a_drop_splits_the_connector_it_lands_on_and_sends_another_round_in_one_undo_step() {
    let (mut s, k1, k2) = crossing(true);
    let steps = crate::snapshot(&s).undo_steps;
    let answer = drop_placeable(&mut s);
    let c = id_of(&answer);
    assert_eq!(answer["split"]["cut"], json!(k1), "{answer}");
    assert!(enters(&rows(&s, k2), box_of(doc(&s), c)).is_none(), "K2 goes round C: {:?}", rows(&s, k2));
    assert_eq!(crate::snapshot(&s).undo_steps, steps + 1, "one undo step");

    let (mut s, _, k2) = crossing(true);
    setting(&mut s, k2, "on_crossover");
    let before = rows(&s, k2);
    drop_placeable(&mut s);
    assert_eq!(rows(&s, k2), before, "K2 at 3 stays");
}

#[test]
fn v18_with_splitting_off_both_connectors_go_round() {
    let (mut s, k1, k2) = crossing(false);
    let c = id_of(&drop_placeable(&mut s));
    for k in [k1, k2] {
        assert!(enters(&rows(&s, k), box_of(doc(&s), c)).is_none(), "{k}: {:?}", rows(&s, k));
    }
}

/// The drawing with splitting off: Rectangles A and B, 2 by 1 in at (2.25, 6.5) and (6.25, 6.5), their connection points deleted, joined by K glued to the whole of each,
/// straight from (3.25, 6.5) to (5.25, 6.5).
fn whole_pair() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "page.set_routing", json!({"split": false}));
    let boxed = |s: &mut Session, x: f64| {
        let id = drop_shape(s, "rectangle", x, 6.5);
        run(s, "shape.resize", json!({"id": id, "x": x - 1.0, "y": 6.0, "width": 2.0, "height": 1.0}));
        run(s, "sheet.delete_section", json!({"id": id, "page": 1, "section": "Connection"}));
        id
    };
    let (a, b) = (boxed(&mut s, 2.25), boxed(&mut s, 6.25));
    let k = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    (s, a, b, k)
}

/// The Rectangle C, 1.5 by 1 in, with its middle at (`x`, `y`): as it drops, no obstacle.
fn rectangle(s: &mut Session, x: f64, y: f64) -> u32 {
    let c = drop_shape(s, "rectangle", x, y);
    run(s, "shape.resize", json!({"id": c, "x": x - 0.75, "y": y - 0.5, "width": 1.5, "height": 1.0}));
    c
}

/// Whether `route` is the one leg from `from` to `to`.
fn one_leg(route: &[P], from: P, to: P) -> bool {
    let near = |a: P, b: P| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
    route.len() == 2 && near(route[0], from) && near(route[1], to)
}

/// With `PageShapeSplit` 0: C dropped across the connector between A and B, or dropped below it and moved up onto it, leaves the connector one straight leg through C, and the
/// move is one step that one Undo takes back.
#[test]
fn place_v5_with_splitting_off_a_shape_dropped_or_moved_across_a_connector_leaves_it_as_it_was() {
    for moved in [false, true] {
        let (mut s, _, _, k) = whole_pair();
        let before = rows(&s, k);
        assert!(one_leg(&before, (3.25, 6.5), (5.25, 6.5)), "{before:?}");
        let c = rectangle(&mut s, 4.25, if moved { 3.0 } else { 6.5 });
        let steps = crate::snapshot(&s).undo_steps;
        if moved {
            run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.0, "dy": 3.5}));
        }
        assert_eq!(rows(&s, k), before, "moved {moved}");
        assert!(enters(&before, box_of(doc(&s), c)).is_some(), "moved {moved}: one straight leg through C");
        if moved {
            assert_eq!(crate::snapshot(&s).undo_steps, steps + 1);
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(rows(&s, k), before);
        }
    }
}

/// With splitting on, the Rectangle C at (4.25, 3) typed to y 6.5 (`shape.place`, Size & Position) splits nothing and is not gone round, being no
/// obstacle: C at (4.25, 6.5), four shapes, and the one connector as it was, straight through C, in one step.
#[test]
fn place_v8_a_typed_move_onto_the_connector_splits_nothing_and_leaves_it_straight_through_the_rectangle() {
    let (mut s, _, _, k) = whole_pair();
    run(&mut s, "page.set_routing", json!({"split": true}));
    let before = rows(&s, k);
    assert!(one_leg(&before, (3.25, 6.5), (5.25, 6.5)), "{before:?}");
    let c = rectangle(&mut s, 4.25, 3.0);
    let steps = crate::snapshot(&s).undo_steps;
    run(&mut s, "shape.place", json!({"ids": [c], "y": 6.5}));
    let [x0, y0, x1, y1] = box_of(doc(&s), c);
    assert!(((x0 + x1) / 2.0 - 4.25).abs() < 1e-6 && ((y0 + y1) / 2.0 - 6.5).abs() < 1e-6, "C at (4.25, 6.5): {:?}", [x0, y0, x1, y1]);
    assert_eq!(doc(&s).pages.get(0).unwrap().shapes.iter().count(), 4, "A, B, C and the one connector: no split");
    assert_eq!(rows(&s, k), before, "the connector as it was");
    assert!(enters(&before, [x0, y0, x1, y1]).is_some(), "straight through C");
    assert_eq!(crate::snapshot(&s).undo_steps, steps + 1, "one step");
}

/// The three edits: C across the line, A moved up 0.5 in, B moved up 0.5 in, then C nudged to the right; returns the session, the connector and its rows after the
/// nudge, with the route of each edit and the first two edits' undo steps asserted.
fn place_v6_edits() -> (Session, u32, Vec<P>) {
    let (mut s, a, b, k) = whole_pair();
    let c = rectangle(&mut s, 4.25, 6.5);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": 0.5}));
    assert!(one_leg(&rows(&s, k), (3.25, 6.75), (5.25, 6.75)), "edit 1: {:?}", rows(&s, k));
    let steps = crate::snapshot(&s).undo_steps;
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": 0.5}));
    let leg = rows(&s, k);
    assert!(one_leg(&leg, (3.25, 7.0), (5.25, 7.0)), "edit 2: {leg:?}");
    assert_eq!(crate::snapshot(&s).undo_steps, steps + 1);
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.25, "dy": 0.0, "keys": true}));
    assert_eq!(rows(&s, k), leg, "edit 3: the nudge leaves the connector");
    assert_eq!(crate::snapshot(&s).undo_steps, steps + 2);
    (s, k, leg)
}

/// C across the line, A moved up 0.5 in: one leg at y 6.75 through C, which is no obstacle; B moved up 0.5 in: one leg along C's top edge; C nudged to the right: the
/// connector as it was.
#[test]
fn place_v6_moves_of_the_glued_shapes_and_a_nudge_of_the_shape() {
    let (s, _, _) = place_v6_edits();
    assert_eq!(check_session(&s), Ok(()));
}

/// Reset Connector on a connector that already lies where a new route puts it leaves its rows as they were and makes no undo step.
#[test]
fn a_reset_of_a_connector_that_lies_where_its_route_goes_makes_no_step() {
    let (mut s, k, leg) = place_v6_edits();
    let held = crate::snapshot(&s);
    run(&mut s, "connector.reset", json!({"ids": [k]}));
    assert_eq!(rows(&s, k), leg, "the same route");
    let now = crate::snapshot(&s);
    assert_eq!((now.undo_steps, now.next_undo), (held.undo_steps, held.next_undo), "no step");
}

/// The Rectangle as it drops, moved onto the line, is gone round under no setting; made placeable, on a page whose `LineToNodeY` is 0.1875 in, it is gone round over the
/// tops of A and B in two bends; moved away again, or deleted, it leaves the connector one leg again at once.
#[test]
fn place_v7_a_placeable_shape_is_gone_round_over_the_tops_and_its_leaving_straightens_the_connector() {
    for mode in ["freely", "as_needed", "never", "on_crossover"] {
        let (mut s, _, _, k) = whole_pair();
        setting(&mut s, k, mode);
        let before = rows(&s, k);
        let c = rectangle(&mut s, 4.25, 3.0);
        run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.0, "dy": 3.5}));
        assert_eq!(rows(&s, k), before, "{mode}");
    }
    let over = [(2.25, 7.0), (2.25, 7.1875), (6.25, 7.1875), (6.25, 7.0)];
    let near = |route: &[P], want: &[P]| {
        route.len() == want.len() && route.iter().zip(want).all(|(p, q)| (p.0 - q.0).abs() < 1e-6 && (p.1 - q.1).abs() < 1e-6)
    };
    for deleted in [false, true] {
        let (mut s, _, _, k) = whole_pair();
        run(&mut s, "page.set_routing", json!({"connector_to_shape": {"x": 0.125, "y": 0.1875}}));
        let c = rectangle(&mut s, 4.25, 3.0);
        run(&mut s, "shape.set_behavior", json!({"ids": [c], "placement": "route_around"}));
        run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.0, "dy": 3.5}));
        let round = rows(&s, k);
        assert!(near(&round, &over), "over the tops in two bends: {round:?}");
        assert_eq!(number_or_zero(doc(&s), k, "ConFixedCode"), 0.0);
        if deleted {
            run(&mut s, "shape.delete", json!({"ids": [c]}));
        } else {
            run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.0, "dy": -3.0}));
        }
        assert!(one_leg(&rows(&s, k), (3.25, 6.5), (5.25, 6.5)), "deleted {deleted}: {:?}", rows(&s, k));
        run(&mut s, "edit.undo", json!({}));
        assert!(near(&rows(&s, k), &over), "deleted {deleted}: Undo gives back the detour");
        assert_eq!(check_session(&s), Ok(()));
    }
}
