//! A connector whose ends lie more than one layer apart takes no room in the layers it skips, so the shapes keep the column, or the row,
//! that the other connectors give them.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::connect::connectors::connect_style::drawn;
use crate::draw::relayout::relayout::{bounds, centres, join, same_places, us_page};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::run;

const DOWN: [P; 3] = [(5.5, 8.5), (5.5, 6.0), (5.5, 3.5)];

/// V11, the column: A where it was, B and C below it on one line, a space of 0.5 in between.
const COLUMN: [P; 3] = [(5.5, 8.5), (5.5, 7.25), (5.5, 6.0)];

type P = (f64, f64);

/// Three Process shapes 1 by 0.75 in at `from`, joined first to second, second to third and first to third by connectors glued to whole shapes, on a US page with a space of 0.5 in.
/// → the session, the shapes and the connector that skips a layer.
fn three(from: [P; 3]) -> (Session, Vec<u32>, u32) {
    let mut s = us_page(0.5);
    let shapes: Vec<u32> = from.iter().map(|&(x, y)| drop_shape(&mut s, "process", x, y)).collect();
    for (a, b) in [(0, 1), (1, 2)] {
        join(&mut s, shapes[a], shapes[b]);
    }
    let skipping = join(&mut s, shapes[0], shapes[2]);
    for &id in &shapes {
        let b = bounds(doc(&s), id);
        assert!((b.2 - b.0 - 1.0).abs() < 1.0e-9 && (b.3 - b.1 - 0.75).abs() < 1.0e-9, "a Process shape of 1 by 0.75 in: {b:?}");
    }
    (s, shapes, skipping)
}

fn lay_out(s: &mut Session, direction: &str, connector_style: &str, appearance: &str) {
    run(
        s,
        "page.relayout",
        json!({"style": "flowchart", "direction": direction, "spacing": 0.5, "connector_style": connector_style, "appearance": appearance, "apply_routing": true}),
    );
}

#[track_caller]
fn assert_path(have: &[P], want: &[P]) {
    assert!(same_places(have, want), "route: got {have:?}, want {want:?}");
}

#[test]
fn a_straight_connector_that_skips_a_layer_leaves_the_shapes_in_one_column_and_goes_through_the_middle_one() {
    let (mut s, shapes, skipping) = three(DOWN);
    lay_out(&mut s, "top_to_bottom", "straight", "straight");
    let d = doc(&s);
    assert!(same_places(&centres(d, &shapes), &COLUMN), "{:?}", centres(d, &shapes));
    assert_path(&route(d, skipping), &[(5.5, 8.125), (5.5, 6.375)]);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Lay Out Shapes"));
}

#[test]
fn a_right_angle_connector_that_skips_a_layer_goes_round_the_shape_between() {
    let (mut s, shapes, skipping) = three(DOWN);
    crate::draw::route::route_settings::put_page(&mut s, "LineToNodeX", "0.25");
    crate::draw::route::route_settings::put_page(&mut s, "LineToNodeY", "0.25");
    lay_out(&mut s, "top_to_bottom", "right_angle", "straight");
    let d = doc(&s);
    assert!(same_places(&centres(d, &shapes), &COLUMN), "{:?}", centres(d, &shapes));
    // Round one side of B at 0.25 in, the level legs in the middle of the gaps: the left one, or its mirror image on the right.
    let round = |x: f64| [(5.5, 8.125), (5.5, 7.875), (x, 7.875), (x, 6.625), (5.5, 6.625), (5.5, 6.375)];
    let got = route(d, skipping);
    assert!(same_places(&got, &round(4.75)) || same_places(&got, &round(6.25)), "{got:?}");
}

#[test]
fn a_curved_connector_that_skips_a_layer_curves_round_the_shape_between() {
    let (mut s, shapes, skipping) = three(DOWN);
    lay_out(&mut s, "top_to_bottom", "right_angle", "curved");
    let d = doc(&s);
    assert!(same_places(&centres(d, &shapes), &COLUMN), "{:?}", centres(d, &shapes));
    let kinds: Vec<String> = crate::draw::shapes::edit::geometry(d, skipping).into_iter().map(|r| r.0).collect();
    assert_eq!(kinds, ["MoveTo", "NURBSTo"]);
    let curve = drawn(d, skipping);
    let (first, last) = (curve[0], *curve.last().unwrap());
    assert!(same_places(&[first, last], &[(5.5, 8.125), (5.5, 6.375)]), "{first:?} {last:?}");
    let b = bounds(d, shapes[1]);
    let inside = |p: &P| p.0 > b.0 + 1.0e-9 && p.0 < b.2 - 1.0e-9 && p.1 > b.1 + 1.0e-9 && p.1 < b.3 - 1.0e-9;
    assert!(!curve.iter().any(inside), "the curve keeps out of B's box");
}

#[test]
fn across_the_page_the_shapes_keep_the_row_the_other_connectors_give_them() {
    let (mut s, shapes, skipping) = three([(2.0, 4.0), (4.5, 4.0), (7.0, 4.0)]);
    lay_out(&mut s, "left_to_right", "straight", "straight");
    let d = doc(&s);
    let at = centres(d, &shapes);
    // The corner rule: A's top left stays. Shapes 1 wide and a space of 0.5 are 1.5 from middle to middle, all on A's line.
    assert!(same_places(&at, &[(2.0, 4.0), (3.5, 4.0), (5.0, 4.0)]), "{at:?}");
    assert_path(&route(d, skipping), &[(2.5, 4.0), (4.5, 4.0)]);
}

#[test]
fn a_label_on_a_connector_that_skips_a_layer_takes_no_room_and_stands_clear_of_the_shape_it_passes() {
    let (mut s, shapes, skipping) = three(DOWN);
    run(&mut s, "shape.set_text", json!({"id": skipping, "text": "only when nothing else will do"}));
    lay_out(&mut s, "top_to_bottom", "right_angle", "straight");
    let d = doc(&s);
    assert!(same_places(&centres(d, &shapes), &COLUMN), "{:?}", centres(d, &shapes));
    let block = diacraft_engine::draw::text_block_place(d, 1, skipping).unwrap();
    let half = num(d, skipping, "TxtWidth") / 2.0;
    assert!(half > 0.25, "a label wider than the space between shapes: {half}");
    let b = bounds(d, shapes[1]);
    assert!(block.pin.0 - half >= b.2 - 1.0e-6 || block.pin.0 + half <= b.0 + 1.0e-6, "the label at {:?}, half {half}, meets B {b:?}", block.pin);
}

/// A diagram that joins nothing across a layer is not touched by the rule: the two shapes under one still sit a space apart.
#[test]
fn connectors_between_neighbouring_layers_still_take_the_room_they_did() {
    let mut s = us_page(0.5);
    let shapes: Vec<u32> = DOWN.iter().map(|&(x, y)| drop_shape(&mut s, "process", x, y)).collect();
    let wires: Vec<u32> = [(0, 1), (0, 2)]
        .iter()
        .map(|&(a, b)| id_of(&run(&mut s, "connector.add", json!({"from": {"id": shapes[a]}, "to": {"id": shapes[b]}}))))
        .collect();
    lay_out(&mut s, "top_to_bottom", "straight", "straight");
    let at = centres(doc(&s), &shapes);
    assert!((at[1].1 - at[2].1).abs() < 1.0e-6 && ((at[2].0 - at[1].0).abs() - 1.5).abs() < 1.0e-6, "{at:?} {wires:?}");
}
