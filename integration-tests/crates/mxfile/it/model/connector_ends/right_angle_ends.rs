//! Where a floating end of a right-angle connector lies (vectors; S-R58): draw.io works out the bends
//! first, and each end is where a level or upright line from the bend next to it meets the outline. Every place is the file's own, in px with y down.

use diacraft_mxfile::Read;

use crate::model::edge_vectors::{begin, edge, end, glue_of, only_connector, way};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

/// The glue of an end to the whole shape.
const WHOLE: u32 = 3;
/// The first `ToPart` of point glue: 100 plus the row.
const POINT: u32 = 100;
const ELBOW: &str = "edgeStyle=elbowEdgeStyle;";
const UPRIGHT: &str = "edgeStyle=elbowEdgeStyle;elbow=vertical;";
const ORTHOGONAL: &str = "edgeStyle=orthogonalEdgeStyle;";

/// What an end is expected to be glued as.
#[derive(Clone, Copy)]
enum Glued {
    Whole,
    Point,
    No,
}

/// The drawing: `a` (80 by 40) at `a_at` or no `a` with a source free at (140, 80), `k` (80 by 40, the keys `shape`) at (360, 230), and a connector with `keys`
/// through `waypoints`.
fn drawing(keys: &str, waypoints: &[(f64, f64)], a_at: Option<(f64, f64)>, shape: &str) -> Read {
    let mut inside = if waypoints.is_empty() { String::new() } else { way(waypoints) };
    let mut cells = vtx("k", "1", shape, 360.0, 230.0, 80.0, 40.0);
    let source = match a_at {
        Some((x, y)) => {
            cells.push_str(&vtx("a", "1", "", x, y, 80.0, 40.0));
            "a"
        }
        None => {
            inside.push_str("<mxPoint x=\"140\" y=\"80\" as=\"sourcePoint\"/>");
            ""
        }
    };
    cells.push_str(&edge("e", keys, source, "k", &inside));
    read_cells(&cells)
}

/// Both ends of the only connector at their places (within 0.5 px) and glued as said.
#[track_caller]
fn ends(read: &Read, from: ((f64, f64), Glued), to: ((f64, f64), Glued)) {
    let c = only_connector(read);
    let glue = glue_of(read, c.id);
    for (name, at, (want, how)) in [("BeginX", begin(&c), from), ("EndX", end(&c), to)] {
        assert!((at.0 - want.0).abs() <= 0.5 && (at.1 - want.1).abs() <= 0.5, "{name}: {at:?} is not {want:?}");
        let part = glue.iter().find(|g| g.0 == name).map(|g| g.4);
        match how {
            Glued::Whole => assert_eq!(part, Some(WHOLE), "{name} is glued to the whole shape"),
            Glued::Point => assert!(part.is_some_and(|p| p >= POINT), "{name} is glued to a point: {part:?}"),
            Glued::No => assert_eq!(part, None, "{name} is not glued"),
        }
    }
}

/// A row of V97: an elbow connector from `a` at (100, 60) through `waypoints`, both ends floating.
#[track_caller]
fn elbow(keys: &str, waypoints: &[(f64, f64)], from: (f64, f64), to: (f64, f64)) {
    let read = drawing(keys, waypoints, Some((100.0, 60.0)), "");
    ends(&read, (from, Glued::Whole), (to, Glued::Whole));
}

/// A row of V98 with both ends floating on shapes with no side.
#[track_caller]
fn floating(keys: &str, waypoints: &[(f64, f64)], a_at: (f64, f64), shape: &str, from: (f64, f64), to: (f64, f64)) {
    let read = drawing(keys, waypoints, Some(a_at), shape);
    ends(&read, (from, Glued::Whole), (to, Glued::Whole));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V97: elbow connectors with waypoints

#[test]
fn v97_an_elbow_route_with_its_waypoint_between_the_shapes_leaves_and_meets_level() {
    elbow(ELBOW, &[(270.0, 165.0)], (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v97_an_elbow_end_is_level_with_a_waypoint_within_the_height_of_its_shape() {
    elbow(ELBOW, &[(270.0, 240.0)], (180.0, 80.0), (360.0, 240.0));
}

#[test]
fn v97_a_vertical_elbow_route_leaves_the_bottom_and_meets_the_top() {
    elbow(UPRIGHT, &[(270.0, 165.0)], (140.0, 100.0), (400.0, 230.0));
}

#[test]
fn v97_a_vertical_elbow_end_is_in_line_with_a_waypoint_within_the_width_of_its_shape() {
    elbow(UPRIGHT, &[(420.0, 165.0)], (140.0, 100.0), (420.0, 230.0));
}

#[test]
fn v97_a_waypoint_left_of_both_shapes_turns_a_vertical_elbow_side_to_side() {
    elbow(UPRIGHT, &[(60.0, 165.0)], (100.0, 80.0), (360.0, 250.0));
}

#[test]
fn v97_a_waypoint_above_both_shapes_turns_an_elbow_top_to_bottom() {
    elbow(ELBOW, &[(270.0, 20.0)], (140.0, 60.0), (400.0, 230.0));
}

#[test]
fn v97_an_elbow_route_does_not_read_its_second_waypoint_for_its_ends() {
    elbow(ELBOW, &[(270.0, 165.0), (420.0, 300.0)], (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v97_a_middle_leg_that_runs_into_a_shape_meets_its_top() {
    elbow(ELBOW, &[(420.0, 165.0)], (180.0, 80.0), (420.0, 230.0));
}

#[test]
fn v97_a_curved_elbow_connector_has_the_ends_of_an_elbow_one() {
    elbow("edgeStyle=elbowEdgeStyle;curved=1;", &[(270.0, 165.0)], (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v97_a_middle_leg_within_the_width_of_the_source_gives_one_bend() {
    elbow(ELBOW, &[(120.0, 165.0)], (120.0, 100.0), (360.0, 250.0));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ S-R58 point 3: bends within a box

#[test]
fn an_elbow_route_with_one_bend_left_gets_no_other_bend() {
    elbow(ELBOW, &[(170.0, 200.0)], (170.0, 100.0), (360.0, 250.0));
}

/// The drawing with `a` at (400, 60), above and a little right of `k`, so that both bends of a side to side route are within the two boxes.
#[track_caller]
fn overlapping(waypoints: &[(f64, f64)]) {
    let read = drawing(ELBOW, waypoints, Some((400.0, 60.0)), "");
    ends(&read, ((420.0, 100.0), Glued::Whole), ((420.0, 230.0), Glued::Whole));
}

#[test]
fn an_elbow_route_with_both_bends_left_out_takes_one_between_the_shapes() {
    overlapping(&[]);
}

#[test]
fn an_elbow_route_with_both_bends_left_out_takes_one_level_with_its_waypoint() {
    overlapping(&[(420.0, 165.0)]);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V98: the other right-angle ends

#[test]
fn v98_an_elbow_connector_with_no_waypoint_runs_side_to_side() {
    floating(ELBOW, &[], (100.0, 60.0), "", (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v98_a_vertical_elbow_connector_with_no_waypoint_runs_top_to_bottom() {
    floating(UPRIGHT, &[], (100.0, 60.0), "", (140.0, 100.0), (400.0, 230.0));
}

#[test]
fn v98_a_side_to_side_connector_leaves_and_meets_level() {
    floating("edgeStyle=sideToSideEdgeStyle;", &[], (100.0, 60.0), "", (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v98_a_top_to_bottom_connector_leaves_and_meets_upright() {
    floating("edgeStyle=topToBottomEdgeStyle;", &[], (100.0, 60.0), "", (140.0, 100.0), (400.0, 230.0));
}

#[test]
fn v98_an_elbow_end_is_placed_by_the_bends_from_a_fixed_begin() {
    let keys = "edgeStyle=elbowEdgeStyle;exitX=1;exitY=0.25;";
    ends(&drawing(keys, &[], Some((100.0, 60.0)), ""), ((180.0, 70.0), Glued::Point), ((360.0, 250.0), Glued::Whole));
}

#[test]
fn v98_an_elbow_end_is_met_on_the_middle_leg_when_both_bends_are_left_out() {
    floating(ELBOW, &[(420.0, 165.0)], (380.0, 60.0), "", (420.0, 100.0), (420.0, 230.0));
}

#[test]
fn v98_shapes_that_overlap_across_take_the_middle_leg_between_them() {
    floating(ELBOW, &[], (380.0, 60.0), "", (410.0, 100.0), (410.0, 230.0));
}

#[test]
fn v98_shapes_that_overlap_down_take_a_vertical_middle_leg_between_them() {
    floating(UPRIGHT, &[], (100.0, 240.0), "", (180.0, 255.0), (360.0, 255.0));
}

#[test]
fn v98_shapes_apart_both_ways_give_an_orthogonal_source_a_side_and_its_target_a_top() {
    floating(ORTHOGONAL, &[], (100.0, 60.0), "", (180.0, 80.0), (400.0, 230.0));
}

#[test]
fn v98_shapes_apart_across_alone_give_orthogonal_ends_their_sides() {
    floating(ORTHOGONAL, &[], (100.0, 210.0), "", (180.0, 230.0), (360.0, 250.0));
}

#[test]
fn v98_shapes_apart_up_and_down_alone_give_orthogonal_ends_a_bottom_and_a_top() {
    floating(ORTHOGONAL, &[], (300.0, 60.0), "", (340.0, 100.0), (400.0, 230.0));
}

#[test]
fn v98_a_target_that_may_not_use_its_top_makes_the_source_leave_by_its_bottom() {
    let read = drawing(ORTHOGONAL, &[], Some((100.0, 60.0)), "portConstraint=eastwest;");
    ends(&read, ((140.0, 100.0), Glued::Whole), ((360.0, 250.0), Glued::Point));
}

#[test]
fn v98_a_free_source_counts_as_a_point_for_the_side_of_the_target() {
    ends(&drawing(ORTHOGONAL, &[], None, ""), ((140.0, 80.0), Glued::No), ((400.0, 230.0), Glued::Whole));
}

#[test]
fn v98_a_turned_target_is_met_on_its_turned_outline() {
    floating(ORTHOGONAL, &[], (100.0, 210.0), "rotation=90;", (180.0, 230.0), (380.0, 250.0));
}

#[test]
fn v98_an_end_after_a_waypoint_is_level_with_it() {
    floating(ORTHOGONAL, &[(140.0, 240.0)], (100.0, 60.0), "", (140.0, 100.0), (360.0, 240.0));
}

#[test]
fn v98_an_end_on_an_ellipse_is_where_the_level_leg_meets_it() {
    floating(ORTHOGONAL, &[(140.0, 240.0)], (100.0, 60.0), "ellipse;", (140.0, 100.0), (365.4, 240.0));
}

#[test]
fn an_end_on_a_rhombus_is_where_the_level_leg_meets_it() {
    floating(ORTHOGONAL, &[(140.0, 240.0)], (100.0, 60.0), "rhombus;", (140.0, 100.0), (380.0, 240.0));
}

#[test]
fn v98_an_end_is_in_line_with_a_waypoint_above_its_shape() {
    floating(ORTHOGONAL, &[(420.0, 80.0)], (100.0, 60.0), "", (180.0, 80.0), (420.0, 230.0));
}

#[test]
fn v98_legs_that_miss_both_shapes_get_a_leg_from_each_centre() {
    floating(ORTHOGONAL, &[(270.0, 165.0)], (100.0, 60.0), "", (140.0, 100.0), (360.0, 250.0));
}

#[test]
fn a_first_waypoint_at_the_place_of_a_fixed_begin_takes_the_first_leg() {
    let keys = "edgeStyle=orthogonalEdgeStyle;exitX=1;exitY=0.5;";
    let read = drawing(keys, &[(180.0, 80.0), (180.0, 150.0)], Some((100.0, 60.0)), "");
    ends(&read, ((180.0, 80.0), Glued::Point), ((360.0, 250.0), Glued::Whole));
}

#[test]
fn v98_a_segment_connector_runs_level_from_the_source_and_turns_in_line_with_the_target() {
    floating("edgeStyle=segmentEdgeStyle;", &[], (100.0, 60.0), "", (180.0, 80.0), (400.0, 230.0));
}

#[test]
fn v98_an_entity_relation_end_is_level_on_the_side_toward_the_other_shape() {
    floating("edgeStyle=entityRelationEdgeStyle;", &[], (100.0, 60.0), "", (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v98_entity_relation_ends_take_the_right_side_when_neither_shape_is_wholly_left() {
    floating("edgeStyle=entityRelationEdgeStyle;", &[], (300.0, 60.0), "", (380.0, 80.0), (440.0, 250.0));
}

#[test]
fn a_right_angle_connector_with_no_edge_style_aims_at_the_centre() {
    let keys = "edgeStyle=elbowEdgeStyle;noEdgeStyle=1;";
    floating(keys, &[], (100.0, 60.0), "", (170.6, 100.0), (369.4, 230.0));
}
