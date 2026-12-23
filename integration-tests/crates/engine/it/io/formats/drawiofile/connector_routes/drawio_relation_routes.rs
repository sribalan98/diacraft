//! A draw.io entity-relation connector opens with DiaCraft's own route between its ends, whatever waypoints the file has (vector
//! V101). Places are the file's own, in px with y down.

use crate::io::formats::drawiofile::connector_routes::drawio_elbow_save::{page, turns_at};
use crate::io::formats::drawiofile::drawio_save_shapes::reopen;

const ENTITY: &str = "edgeStyle=entityRelationEdgeStyle;";

/// The page with `waypoints` opens with the route `want`, which is the route of the page without them.
#[track_caller]
fn routed(keys: &str, waypoints: &[(f64, f64)], a_at: Option<(f64, f64)>, want: &[(f64, f64)]) {
    let style = format!("{ENTITY}{keys}");
    turns_at(&reopen(&page(&style, waypoints, a_at, "")), want, "with waypoints");
    turns_at(&reopen(&page(&style, &[], a_at, "")), want, "without them");
}

#[test]
fn v101_fixed_ends_are_joined_as_without_the_waypoint() {
    let keys = "exitX=1;exitY=0.25;entryX=0;entryY=0.75;";
    routed(keys, &[(270.0, 20.0)], Some((100.0, 60.0)), &[(180.0, 70.0), (270.0, 70.0), (270.0, 260.0), (360.0, 260.0)]);
}

#[test]
fn v101_free_ends_are_joined_as_without_the_waypoint() {
    routed("", &[(270.0, 20.0)], None, &[(140.0, 80.0), (270.0, 80.0), (270.0, 250.0), (400.0, 250.0)]);
}

#[test]
fn v101_stubs_that_pass_each_other_are_joined_as_without_the_waypoint() {
    let keys = "exitX=1;exitY=0.5;entryX=0;entryY=0.5;";
    let route = [(380.0, 80.0), (405.0, 80.0), (405.0, 165.0), (335.0, 165.0), (335.0, 250.0), (360.0, 250.0)];
    routed(keys, &[(500.0, 20.0)], Some((300.0, 60.0)), &route);
}
