//! The route of an elbow connector with waypoints (vector V99): the bends draw.io works out from the first waypoint alone, in place of
//! the waypoints. Every place is the file's own, in px with y down.

use diacraft_mxfile::Read;

use crate::model::edge_vectors::{edge, only_connector, route, way};
use crate::model::mapping_vectors::shapes_model::{S, read_cells, vtx};

const ELBOW: &str = "edgeStyle=elbowEdgeStyle;";

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.5
}

/// Whether `b` lies on a level or an upright leg from `a` to `c`.
fn on_leg(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> bool {
    let between = |x: f64, from: f64, to: f64| x >= from.min(to) - 0.5 && x <= from.max(to) + 0.5;
    (near(a.0, b.0) && near(b.0, c.0) && between(b.1, a.1, c.1)) || (near(a.1, b.1) && near(b.1, c.1) && between(b.0, a.0, c.0))
}

/// The points of `path` that do not lie on a straight leg.
fn turns(path: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for p in path {
        if out.last().is_some_and(|&last| near(last.0, p.0) && near(last.1, p.1)) {
            continue;
        }
        while let [.., a, b] = out[..] {
            if on_leg(a, b, p) {
                out.pop();
            } else {
                break;
            }
        }
        out.push(p);
    }
    out
}

/// The only connector turns at these places and at no other.
#[track_caller]
fn turns_at(read: &Read, want: &[(f64, f64)]) {
    let got = turns(route(&only_connector(read)));
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| near(g.0, w.0) && near(g.1, w.1)), "{got:?} is not {want:?}");
}

/// The page of a row with shapes: `a` (80 by 40) at `a_at`, `k` at (360, 230), and an elbow connector with `keys` from `a` to `k` through `waypoints`.
fn drawing(keys: &str, waypoints: &[(f64, f64)], a_at: (f64, f64)) -> Read {
    let mut cells = vtx("k", "1", "", 360.0, 230.0, 80.0, 40.0);
    cells.push_str(&vtx("a", "1", "", a_at.0, a_at.1, 80.0, 40.0));
    cells.push_str(&edge("e", &format!("{ELBOW}{keys}"), "a", "k", &way(waypoints)));
    read_cells(&cells)
}

/// The page of a row with free ends, at (140, 80) and (400, 250).
fn free(waypoints: &[(f64, f64)]) -> Read {
    let inside = format!("<mxPoint x=\"140\" y=\"80\" as=\"sourcePoint\"/><mxPoint x=\"400\" y=\"250\" as=\"targetPoint\"/>{}", way(waypoints));
    read_cells(&edge("e", ELBOW, "", "", &inside))
}

#[test]
fn v99_an_elbow_route_is_the_bends_of_its_first_waypoint() {
    let read = drawing("", &[(270.0, 165.0), (420.0, 300.0)], (100.0, 60.0));
    turns_at(&read, &[(180.0, 80.0), (270.0, 80.0), (270.0, 250.0), (360.0, 250.0)]);
}

#[test]
fn v99_a_vertical_elbow_route_runs_level_at_its_first_waypoint() {
    let read = drawing("elbow=vertical;", &[(270.0, 165.0), (300.0, 200.0)], (100.0, 60.0));
    turns_at(&read, &[(140.0, 100.0), (140.0, 165.0), (400.0, 165.0), (400.0, 230.0)]);
}

#[test]
fn v99_the_waypoints_after_the_first_do_not_change_an_elbow_route() {
    let read = drawing("", &[(270.0, 240.0), (60.0, 165.0), (420.0, 20.0)], (100.0, 60.0));
    turns_at(&read, &[(180.0, 80.0), (270.0, 80.0), (270.0, 240.0), (360.0, 240.0)]);
}

#[test]
fn v99_a_bend_within_a_box_is_no_point_of_the_route() {
    let read = drawing("", &[(420.0, 165.0), (270.0, 300.0)], (100.0, 60.0));
    turns_at(&read, &[(180.0, 80.0), (420.0, 80.0), (420.0, 230.0)]);
}

#[test]
fn v99_a_waypoint_left_of_both_shapes_turns_the_route_side_to_side() {
    let read = drawing("elbow=vertical;", &[(60.0, 165.0), (270.0, 20.0)], (100.0, 60.0));
    turns_at(&read, &[(100.0, 80.0), (60.0, 80.0), (60.0, 250.0), (360.0, 250.0)]);
}

#[test]
fn v99_two_bends_at_one_place_are_one() {
    let read = drawing("", &[(270.0, 240.0), (420.0, 300.0)], (100.0, 215.0));
    turns_at(&read, &[(180.0, 240.0), (360.0, 240.0)]);
    assert_eq!(route(&only_connector(&read)).len(), 3, "the bend stays a point of the path");
}

#[test]
fn v99_a_curved_elbow_connector_curves_over_the_bends() {
    let rows = |read: &Read| format!("{:?}", S(&only_connector(read)).geo()[0].section.rows);
    let curved = drawing("curved=1;", &[(270.0, 165.0), (420.0, 300.0)], (100.0, 60.0));
    let inside = format!(
        "<mxPoint x=\"180\" y=\"80\" as=\"sourcePoint\"/><mxPoint x=\"360\" y=\"250\" as=\"targetPoint\"/>{}",
        way(&[(270.0, 80.0), (270.0, 250.0)])
    );
    let over_the_bends = read_cells(&edge("e", "curved=1;", "", "", &inside));
    assert_eq!(rows(&curved), rows(&over_the_bends));
}

#[test]
fn v99_an_elbow_route_between_fixed_ends_takes_the_bends() {
    let read = drawing("exitX=1;exitY=0.25;entryX=0;entryY=0.75;", &[(270.0, 165.0), (300.0, 200.0)], (100.0, 60.0));
    turns_at(&read, &[(180.0, 70.0), (270.0, 70.0), (270.0, 260.0), (360.0, 260.0)]);
}

#[test]
fn v99_an_elbow_route_between_free_ends_takes_the_bends() {
    turns_at(&free(&[(270.0, 120.0), (300.0, 200.0)]), &[(140.0, 80.0), (270.0, 80.0), (270.0, 250.0), (400.0, 250.0)]);
}

#[test]
fn v99_an_elbow_route_does_not_turn_at_the_height_of_its_waypoint() {
    turns_at(&free(&[(270.0, 120.0)]), &[(140.0, 80.0), (270.0, 80.0), (270.0, 250.0), (400.0, 250.0)]);
}

#[test]
fn v99_a_vertical_elbow_route_between_fixed_ends_turns_at_its_waypoint() {
    let read = drawing("elbow=vertical;exitX=1;exitY=0.5;entryX=0;entryY=0.5;", &[(270.0, 165.0)], (100.0, 60.0));
    turns_at(&read, &[(180.0, 80.0), (180.0, 165.0), (360.0, 165.0), (360.0, 250.0)]);
}

#[test]
fn an_elbow_route_with_no_bend_left_joins_its_two_ends() {
    let read = drawing("", &[(420.0, 250.0)], (400.0, 60.0));
    turns_at(&read, &[(440.0, 100.0), (440.0, 230.0)]);
}
