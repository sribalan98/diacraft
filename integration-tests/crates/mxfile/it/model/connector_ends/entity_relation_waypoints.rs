//! The waypoints of an entity-relation connector (vector V101; S-R58 point 2): draw.io reads none of them, so
//! the connector is the one without them. Every place is the file's own, in px with y down.

use diacraft_mxfile::Read;

use crate::model::edge_vectors::{begin, edge, end, glue_of, only_connector, way};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

const ENTITY: &str = "edgeStyle=entityRelationEdgeStyle;";

/// The page of V101: `k` at (360, 230), and a connector with `keys` through `waypoints`, from `a` at `a_at` to `k`, or with free ends at (140, 80) and (400, 250).
fn drawing(keys: &str, waypoints: &[(f64, f64)], a_at: Option<(f64, f64)>) -> Read {
    let mut inside = if waypoints.is_empty() { String::new() } else { way(waypoints) };
    let mut cells = vtx("k", "1", "", 360.0, 230.0, 80.0, 40.0);
    let (source, target) = match a_at {
        Some((x, y)) => {
            cells.push_str(&vtx("a", "1", "", x, y, 80.0, 40.0));
            ("a", "k")
        }
        None => {
            inside.push_str("<mxPoint x=\"140\" y=\"80\" as=\"sourcePoint\"/><mxPoint x=\"400\" y=\"250\" as=\"targetPoint\"/>");
            ("", "")
        }
    };
    cells.push_str(&edge("e", &format!("{ENTITY}{keys}"), source, target, &inside));
    read_cells(&cells)
}

/// The connector with `waypoints` is the one without them, in every cell, in its glue and in what is left to route, and it ends at `from` and `to` (within 0.5 px).
#[track_caller]
fn same_as_without(keys: &str, waypoints: &[(f64, f64)], a_at: Option<(f64, f64)>, from: (f64, f64), to: (f64, f64)) {
    let (with, without) = (drawing(keys, waypoints, a_at), drawing(keys, &[], a_at));
    let (c, d) = (only_connector(&with), only_connector(&without));
    assert_eq!(format!("{:?}", c.sheet), format!("{:?}", d.sheet));
    assert_eq!(glue_of(&with, c.id), glue_of(&without, d.id));
    assert_eq!(with.report.to_route.len(), without.report.to_route.len());
    for (name, at, want) in [("BeginX", begin(&c), from), ("EndX", end(&c), to)] {
        assert!((at.0 - want.0).abs() <= 0.5 && (at.1 - want.1).abs() <= 0.5, "{name}: {at:?} is not {want:?}");
    }
}

#[test]
fn v101_a_waypoint_of_an_entity_relation_connector_moves_neither_end() {
    same_as_without("", &[(480.0, 150.0)], Some((100.0, 60.0)), (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v101_two_waypoints_of_an_entity_relation_connector_are_left_out() {
    same_as_without("", &[(270.0, 20.0), (300.0, 300.0)], Some((100.0, 60.0)), (180.0, 80.0), (360.0, 250.0));
}

#[test]
fn v101_shapes_neither_wholly_left_are_met_on_the_right_whatever_the_waypoint() {
    same_as_without("", &[(270.0, 165.0)], Some((300.0, 60.0)), (380.0, 80.0), (440.0, 250.0));
}

#[test]
fn v101_fixed_ends_of_an_entity_relation_connector_keep_their_places() {
    same_as_without("exitX=1;exitY=0.25;entryX=0;entryY=0.75;", &[(270.0, 20.0)], Some((100.0, 60.0)), (180.0, 70.0), (360.0, 260.0));
}

#[test]
fn v101_free_ends_of_an_entity_relation_connector_keep_their_places() {
    same_as_without("", &[(270.0, 20.0)], None, (140.0, 80.0), (400.0, 250.0));
}

#[test]
fn v101_fixed_ends_whose_stubs_pass_each_other_keep_their_places() {
    same_as_without("exitX=1;exitY=0.5;entryX=0;entryY=0.5;", &[(500.0, 20.0)], Some((300.0, 60.0)), (380.0, 80.0), (360.0, 250.0));
}

#[test]
fn v101_a_curved_entity_relation_connector_curves_over_the_route_without_its_waypoint() {
    same_as_without("curved=1;", &[(480.0, 150.0)], Some((100.0, 60.0)), (180.0, 80.0), (360.0, 250.0));
}
