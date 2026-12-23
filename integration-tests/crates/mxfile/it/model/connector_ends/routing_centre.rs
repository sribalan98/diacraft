//! The routing centre of a shape (vector V102; S-R58): `routingCenterX` and
//! `routingCenterY` move the centre a right-angle end is level or in line with. Every place is the file's own, in px with y down.

use diacraft_mxfile::Read;

use crate::model::edge_vectors::{begin, edge, end, glue_of, only_connector, way};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx, warning};

const ENTITY: &str = "edgeStyle=entityRelationEdgeStyle;";
const ELBOW: &str = "edgeStyle=elbowEdgeStyle;";
const ORTHOGONAL: &str = "edgeStyle=orthogonalEdgeStyle;";

/// The glue of an end to the whole shape.
const WHOLE: u32 = 3;
/// The first `ToPart` of point glue: 100 plus the row.
const POINT: u32 = 100;

/// The page of V102: `k` (80 by 40) at (360, 230) with the keys `k`, `a` (80 by 40) at `a_at` with the keys `a`, and a connector with `keys` through `waypoints`, both ends floating.
fn drawing(keys: &str, waypoints: &[(f64, f64)], a_at: (f64, f64), a: &str, k: &str) -> Read {
    let inside = if waypoints.is_empty() { String::new() } else { way(waypoints) };
    let cells = format!(
        "{}{}{}",
        vtx("k", "1", k, 360.0, 230.0, 80.0, 40.0),
        vtx("a", "1", a, a_at.0, a_at.1, 80.0, 40.0),
        edge("e", keys, "a", "k", &inside)
    );
    read_cells(&cells)
}

/// The ends are at `from` and `to` (within 0.5 px), the end glued to the whole shape unless `to_point`, and neither key is named among the ignored ones.
#[track_caller]
fn ends(read: &Read, from: (f64, f64), to: (f64, f64), to_point: bool) {
    let c = only_connector(read);
    let glue = glue_of(read, c.id);
    for (name, at, want) in [("BeginX", begin(&c), from), ("EndX", end(&c), to)] {
        assert!((at.0 - want.0).abs() <= 0.5 && (at.1 - want.1).abs() <= 0.5, "{name}: {at:?} is not {want:?}");
    }
    let part = |cell: &str| glue.iter().find(|g| g.0 == cell).map(|g| g.4);
    assert_eq!(part("BeginX"), Some(WHOLE), "the begin");
    let end = part("EndX");
    assert!(if to_point { end.is_some_and(|p| p >= POINT) } else { end == Some(WHOLE) }, "the end: {end:?}");
    let ignored = format!("{:?}", warning(read, "drawio_style_keys_ignored"));
    assert!(!ignored.contains("routingCenter"), "{ignored}");
}

#[track_caller]
fn row(keys: &str, waypoints: &[(f64, f64)], a_at: (f64, f64), shapes: (&str, &str), from: (f64, f64), to: (f64, f64)) {
    ends(&drawing(keys, waypoints, a_at, shapes.0, shapes.1), from, to, false);
}

#[test]
fn v102_an_entity_relation_end_is_level_with_the_routing_centre_at_a_corner() {
    row(ENTITY, &[], (100.0, 60.0), ("", "routingCenterY=0.5;"), (180.0, 80.0), (360.0, 270.0));
}

#[test]
fn v102_a_negative_routing_centre_moves_an_entity_relation_end_up() {
    row(ENTITY, &[], (100.0, 60.0), ("", "routingCenterY=-0.25;"), (180.0, 80.0), (360.0, 240.0));
}

#[test]
fn v102_the_routing_centre_of_the_source_moves_its_end() {
    row(ENTITY, &[], (100.0, 60.0), ("routingCenterY=0.5;", ""), (180.0, 100.0), (360.0, 250.0));
}

#[test]
fn v102_a_routing_centre_moved_across_leaves_a_level_end_where_it_was() {
    row(ENTITY, &[], (100.0, 60.0), ("", "routingCenterX=-0.5;"), (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v102_an_end_that_a_side_holds_is_glued_to_the_point_level_with_the_routing_centre() {
    let read = drawing(ENTITY, &[], (300.0, 60.0), "", "portConstraint=west;routingCenterY=0.5;");
    ends(&read, (380.0, 80.0), (360.0, 270.0), true);
}

#[test]
fn v102_a_turned_shape_moves_its_routing_centre_by_shares_of_its_box_before_the_turn() {
    row(ENTITY, &[], (100.0, 60.0), ("", "rotation=90;routingCenterY=0.5;"), (180.0, 80.0), (380.0, 270.0));
}

#[test]
fn v102_an_elbow_end_is_level_with_the_routing_centre() {
    row(ELBOW, &[], (100.0, 60.0), ("", "routingCenterY=0.25;"), (180.0, 80.0), (360.0, 260.0));
}

#[test]
fn v102_a_vertical_elbow_end_is_in_line_with_the_routing_centre() {
    let keys = "edgeStyle=elbowEdgeStyle;elbow=vertical;";
    row(keys, &[], (100.0, 60.0), ("", "routingCenterX=-0.25;"), (140.0, 100.0), (380.0, 230.0));
}

#[test]
fn v102_a_waypoint_goes_before_the_routing_centre_of_an_elbow_end() {
    row(ELBOW, &[(270.0, 240.0)], (100.0, 60.0), ("", "routingCenterY=0.25;"), (180.0, 80.0), (360.0, 240.0));
}

#[test]
fn v102_the_legs_of_an_orthogonal_route_leave_the_routing_centres() {
    let shapes = ("routingCenterX=0.25;", "routingCenterY=0.25;");
    row(ORTHOGONAL, &[(270.0, 165.0)], (100.0, 60.0), shapes, (160.0, 100.0), (360.0, 260.0));
}

#[test]
fn v102_an_orthogonal_connector_with_no_waypoint_does_not_read_the_routing_centre() {
    row(ORTHOGONAL, &[], (100.0, 210.0), ("", "routingCenterY=0.25;"), (180.0, 230.0), (360.0, 250.0));
}

#[test]
fn v102_a_straight_connector_does_not_read_the_routing_centre() {
    row("", &[], (100.0, 60.0), ("", "routingCenterY=0.25;"), (170.6, 100.0), (369.4, 230.0));
}
