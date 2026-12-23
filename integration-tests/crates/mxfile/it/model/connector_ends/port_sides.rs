//! The sides a `portConstraint` allows (vectors; S-R30): which connectors read
//! a side, and which side and point an end takes. Every place is the file's own, in px with y down.

use diacraft_mxfile::Read;

use crate::model::edge_vectors::{begin, edge, end, glue_of, only_connector, way};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx, warning};

const RIGHT_ANGLE: &str = "edgeStyle=orthogonalEdgeStyle;";
const ENTITY: &str = "edgeStyle=entityRelationEdgeStyle;";

/// The glue of an end to the whole shape.
const WHOLE: u32 = 3;
/// The first `ToPart` of point glue: 100 plus the row.
const POINT: u32 = 100;

/// Vectors give places to 0.5 px.
fn within(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).abs() <= 0.5 && (got.1 - want.1).abs() <= 0.5, "{what}: {got:?} is not {want:?}");
}

/// The place of an end of the only connector (the begin when `source`), and its `ToPart`.
fn end_of(read: &Read, source: bool) -> ((f64, f64), u32) {
    let c = only_connector(read);
    let glue = glue_of(read, c.id);
    let at = if source { begin(&c) } else { end(&c) };
    (at, glue[usize::from(!source)].4)
}

#[track_caller]
fn glued_by_point(read: &Read, source: bool, want: (f64, f64)) {
    let (at, part) = end_of(read, source);
    within(at, want, "the end");
    assert!(part >= POINT, "point glue, not ToPart {part}");
}

#[track_caller]
fn glued_to_the_whole(read: &Read, source: bool, want: (f64, f64)) {
    let (at, part) = end_of(read, source);
    within(at, want, "the end");
    assert_eq!(part, WHOLE, "glued to the whole shape");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a shape in a group

/// A shape `a` at the left, and a group `g` with the keys `group` that holds `k` (keys `shape`) with its centre at (400, 250), joined by a right-angle connector.
fn grouped(group: &str, shape: &str) -> Read {
    let cells = format!(
        "{}{}{}{}",
        vtx("a", "1", "", 100.0, 230.0, 80.0, 40.0),
        vtx("g", "1", &format!("group;{group}"), 300.0, 200.0, 200.0, 100.0),
        vtx("k", "g", shape, 60.0, 30.0, 80.0, 40.0),
        edge("e", RIGHT_ANGLE, "a", "k", "")
    );
    read_cells(&cells)
}

#[test]
fn v93_a_group_flipped_across_does_not_mirror_the_side() {
    glued_by_point(&grouped("flipH=1;", "portConstraint=east;"), false, (440.0, 250.0));
}

#[test]
fn v93_a_group_flipped_down_does_not_mirror_the_side() {
    glued_by_point(&grouped("flipV=1;", "portConstraint=south;"), false, (400.0, 270.0));
}

#[test]
fn v93_a_group_flipped_both_ways_does_not_mirror_the_side() {
    glued_by_point(&grouped("flipH=1;flipV=1;", "portConstraint=east;"), false, (440.0, 250.0));
}

#[test]
fn v93_a_shape_flipped_across_does_not_mirror_the_side() {
    glued_by_point(&grouped("", "portConstraint=east;flipH=1;"), false, (440.0, 250.0));
}

#[test]
fn v93_a_shape_flipped_down_does_not_mirror_the_side() {
    glued_by_point(&grouped("", "portConstraint=south;flipV=1;"), false, (400.0, 270.0));
}

#[test]
fn v93_a_flipped_shape_in_a_flipped_group_does_not_mirror_the_side() {
    glued_by_point(&grouped("flipH=1;", "portConstraint=east;flipH=1;"), false, (440.0, 250.0));
}

#[test]
fn v94_a_turned_shape_without_the_rotation_key_does_not_turn_the_side() {
    glued_by_point(&grouped("rotation=90;", "portConstraint=east;rotation=90;"), false, (420.0, 250.0));
}

#[test]
fn v94_the_rotation_key_turns_the_side_a_quarter_clockwise() {
    glued_by_point(&grouped("rotation=90;", "portConstraint=east;rotation=90;portConstraintRotation=1;"), false, (400.0, 290.0));
}

#[test]
fn v94_a_turn_of_270_degrees_is_a_quarter_turn_back() {
    glued_by_point(&grouped("rotation=270;", "portConstraint=east;rotation=270;portConstraintRotation=1;"), false, (400.0, 210.0));
}

#[test]
fn v94_a_group_turn_does_not_turn_the_side_of_a_shape_with_no_turn_of_its_own() {
    glued_by_point(&grouped("rotation=90;", "portConstraint=east;portConstraintRotation=1;"), false, (440.0, 250.0));
}

#[test]
fn v94_a_turn_of_30_degrees_turns_no_side_and_the_end_lies_level_with_the_centre() {
    for keys in ["portConstraint=east;rotation=30;", "portConstraint=east;rotation=30;portConstraintRotation=1;"] {
        glued_by_point(&grouped("rotation=30;", keys), false, (440.0, 250.0));
    }
}

#[test]
fn v94_a_turn_of_60_degrees_is_a_quarter_turn_and_the_end_lies_upright_from_the_centre() {
    glued_by_point(&grouped("rotation=60;", "portConstraint=east;rotation=60;portConstraintRotation=1;"), false, (400.0, 290.0));
}

#[test]
fn a_turn_of_45_degrees_turns_no_side_and_135_degrees_turns_it_half_way_round() {
    let half = 20.0 * std::f64::consts::SQRT_2;
    let turned = |rotation: u32| grouped("", &format!("portConstraint=east;rotation={rotation};portConstraintRotation=1;"));
    glued_by_point(&turned(45), false, (400.0 + half, 250.0));
    glued_by_point(&turned(135), false, (400.0 - half, 250.0));
}

#[test]
fn the_rotation_key_of_a_port_constraint_is_not_counted_as_ignored() {
    let read = grouped("", "portConstraint=east;rotation=90;portConstraintRotation=1;");
    let ignored = warning(&read, "drawio_style_keys_ignored");
    assert!(!format!("{ignored:?}").contains("portConstraintRotation"), "{ignored:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ connectors that read no side

/// The drawing of V95: `a` (80 by 40) at `a_at`, `k` with the keys `shape` and its centre at (400, 250), and a connector with `keys` and the waypoint `mid` from `a` to `k`, or
/// from `k` to `a` when `from_k`.
fn joined(keys: &str, mid: Option<(f64, f64)>, a_at: (f64, f64), shape: &str, from_k: bool) -> Read {
    let inside = mid.map_or(String::new(), |p| way(&[p]));
    let (source, target) = if from_k { ("k", "a") } else { ("a", "k") };
    let cells = format!(
        "{}{}{}",
        vtx("k", "1", shape, 360.0, 230.0, 80.0, 40.0),
        vtx("a", "1", "", a_at.0, a_at.1, 80.0, 40.0),
        edge("e", keys, source, target, &inside)
    );
    read_cells(&cells)
}

#[test]
fn v95_a_straight_connector_from_above_meets_the_top_of_a_shape_with_eastwest() {
    glued_to_the_whole(&joined("", None, (300.0, 60.0), "portConstraint=eastwest;", false), false, (392.9, 230.0));
}

#[test]
fn v95_a_straight_connector_with_a_waypoint_meets_the_outline_toward_it() {
    glued_to_the_whole(&joined("", Some((480.0, 150.0)), (300.0, 60.0), "portConstraint=west;", false), false, (416.0, 230.0));
}

#[test]
fn v95_a_straight_connector_does_not_read_its_own_port_constraint() {
    glued_to_the_whole(&joined("targetPortConstraint=west;", None, (300.0, 60.0), "", false), false, (392.9, 230.0));
}

#[test]
fn v95_a_curved_connector_reads_no_side() {
    glued_to_the_whole(&joined("curved=1;", None, (300.0, 60.0), "portConstraint=eastwest;", false), false, (392.9, 230.0));
}

#[test]
fn v95_a_right_angle_connector_with_a_waypoint_reads_no_side() {
    glued_to_the_whole(&joined(RIGHT_ANGLE, Some((400.0, 150.0)), (300.0, 60.0), "portConstraint=east;", false), false, (400.0, 230.0));
}

#[test]
fn v95_a_curved_right_angle_connector_with_a_waypoint_reads_no_side() {
    let keys = format!("{RIGHT_ANGLE}curved=1;");
    glued_to_the_whole(&joined(&keys, Some((400.0, 150.0)), (300.0, 60.0), "portConstraint=east;", false), false, (400.0, 230.0));
}

#[test]
fn v95_an_elbow_connector_reads_no_side() {
    glued_to_the_whole(&joined("edgeStyle=elbowEdgeStyle;", None, (100.0, 230.0), "portConstraint=north;", false), false, (360.0, 250.0));
}

#[test]
fn v95_an_elbow_connector_with_a_waypoint_reads_no_side() {
    glued_to_the_whole(
        &joined("edgeStyle=elbowEdgeStyle;", Some((270.0, 250.0)), (100.0, 60.0), "portConstraint=north;", false),
        false,
        (360.0, 250.0),
    );
}

#[test]
fn a_connector_with_no_edge_style_reads_no_side() {
    let keys = format!("{RIGHT_ANGLE}noEdgeStyle=1;");
    glued_to_the_whole(&joined(&keys, None, (300.0, 60.0), "portConstraint=eastwest;", false), false, (392.9, 230.0));
}

#[test]
fn a_loop_with_a_waypoint_reads_no_side() {
    let cells =
        format!("{}{}", vtx("k", "1", "portConstraint=west;", 360.0, 230.0, 80.0, 40.0), edge("e", ENTITY, "k", "k", &way(&[(480.0, 150.0)])));
    let read = read_cells(&cells);
    let c = only_connector(&read);
    let parts: Vec<u32> = glue_of(&read, c.id).iter().map(|g| g.4).collect();
    assert_eq!(parts, [WHOLE, WHOLE], "both ends glued to the whole shape");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the connectors that read a side

#[test]
fn v96_a_right_angle_connector_takes_the_side_toward_the_other_centre() {
    glued_by_point(&joined(RIGHT_ANGLE, None, (300.0, 60.0), "portConstraint=eastwest;", false), false, (360.0, 250.0));
}

#[test]
fn v96_a_curved_right_angle_connector_reads_the_side() {
    let keys = format!("{RIGHT_ANGLE}curved=1;");
    glued_by_point(&joined(&keys, None, (300.0, 60.0), "portConstraint=east;", false), false, (440.0, 250.0));
}

#[test]
fn v96_centres_in_line_give_a_right_angle_target_its_right_side() {
    glued_by_point(&joined(RIGHT_ANGLE, None, (360.0, 60.0), "portConstraint=eastwest;", false), false, (440.0, 250.0));
}

#[test]
fn v96_centres_in_line_give_a_right_angle_source_its_left_side() {
    glued_by_point(&joined(RIGHT_ANGLE, None, (360.0, 60.0), "portConstraint=eastwest;", true), true, (360.0, 250.0));
}

#[test]
fn v96_an_entity_relation_target_takes_the_right_side_unless_the_other_shape_is_wholly_left() {
    glued_by_point(&joined(ENTITY, None, (300.0, 60.0), "portConstraint=eastwest;", false), false, (440.0, 250.0));
}

#[test]
fn v96_an_entity_relation_source_takes_the_right_side_unless_the_other_shape_is_wholly_left() {
    glued_by_point(&joined(ENTITY, None, (300.0, 60.0), "portConstraint=eastwest;", true), true, (440.0, 250.0));
}

#[test]
fn v96_an_entity_relation_end_takes_the_left_side_when_the_other_shape_is_wholly_left() {
    glued_by_point(&joined(ENTITY, None, (100.0, 60.0), "portConstraint=eastwest;", false), false, (360.0, 250.0));
}

#[test]
fn v96_an_entity_relation_connector_does_not_read_its_waypoint_for_the_side() {
    glued_by_point(&joined(ENTITY, Some((480.0, 150.0)), (100.0, 60.0), "portConstraint=eastwest;", false), false, (360.0, 250.0));
}

#[test]
fn v96_an_entity_relation_end_reads_north_as_the_right_side() {
    glued_by_point(&joined(ENTITY, None, (100.0, 230.0), "portConstraint=north;", false), false, (440.0, 250.0));
}

#[test]
fn centres_in_line_give_a_right_angle_target_its_bottom_with_northsouth() {
    glued_by_point(&joined(RIGHT_ANGLE, None, (100.0, 230.0), "portConstraint=northsouth;", false), false, (400.0, 270.0));
}

#[test]
fn an_entity_relation_source_with_a_free_target_leaves_by_the_right_side() {
    let cells = format!(
        "{}{}",
        vtx("k", "1", "portConstraint=eastwest;", 360.0, 230.0, 80.0, 40.0),
        edge("e", ENTITY, "k", "", "<mxPoint x=\"100\" y=\"250\" as=\"targetPoint\"/>")
    );
    let read = read_cells(&cells);
    let c = only_connector(&read);
    within(begin(&c), (440.0, 250.0), "the source");
    assert!(glue_of(&read, c.id)[0].4 >= POINT);
}

/// A port of 10 by 10 px on the box `p` at (300, 200), 200 by 100, at the share `x` of its width.
fn port(x: f64) -> String {
    format!(
        "<mxCell id=\"k\" value=\"\" style=\"portConstraint=eastwest;\" vertex=\"1\" parent=\"p\"><mxGeometry x=\"{x}\" y=\"0.5\" width=\"10\" height=\"10\" relative=\"1\" as=\"geometry\"><mxPoint x=\"-5\" y=\"-5\" as=\"offset\"/></mxGeometry></mxCell>"
    )
}

#[test]
fn an_entity_relation_end_on_a_port_takes_the_side_of_the_half_of_its_parent() {
    for (share, other, want) in [(0.0, 600.0, (295.0, 250.0)), (1.0, 100.0, (505.0, 250.0))] {
        let cells = format!(
            "{}{}{}{}",
            vtx("p", "1", "", 300.0, 200.0, 200.0, 100.0),
            port(share),
            vtx("a", "1", "", other, 230.0, 80.0, 40.0),
            edge("e", ENTITY, "a", "k", "")
        );
        glued_by_point(&read_cells(&cells), false, want);
    }
}
