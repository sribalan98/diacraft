//! A save of a curved connector keeps each end where it was: written at its place when its leg runs beside the shape's centre, else left floating
//! (M-OUT-REREAD, vector V103). Places are the file's own, in px with y down.

use diacraft_doc::Document;

use crate::io::formats::drawiofile::connector_routes::drawio_elbow_save::{page, parts, shares};
use crate::io::formats::drawiofile::drawio_save_shapes::{attr, cell, key_of, reopen, save};

/// The waypoints of the edge `id` of the saved text, in px, read against the place of `k`, which is at (360, 230).
fn written_waypoints(text: &str, id: &str, k_id: &str) -> Vec<(f64, f64)> {
    let geometry = |id: &str| {
        let element = cell(text, id);
        &element[element.find("<mxGeometry").expect("a geometry")..]
    };
    let number = |element: &str, name: &str| attr(element, name).map_or(0.0, |v| v.parse::<f64>().expect("a number"));
    let k = geometry(k_id);
    let (dx, dy) = (360.0 - number(k, "x"), 230.0 - number(k, "y"));
    let edge = geometry(id);
    let Some(start) = edge.find("<Array") else { return Vec::new() };
    let list = &edge[start..edge.find("</Array>").expect("the end of the points")];
    list.match_indices("<mxPoint").map(|(at, _)| (number(&list[at..], "x") + dx, number(&list[at..], "y") + dy)).collect()
}

/// The rows of the connector's `Geometry`: each row's type, and the number of each of its cells to a millionth of an inch.
fn path_of(doc: &Document) -> Vec<(String, Vec<(String, String)>)> {
    let (connector, _) = parts(doc);
    let rows = connector.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").flat_map(|s| s.rows.iter());
    rows.map(|row| {
        let number = |value: Option<&diacraft_doc::Value>| (value.and_then(diacraft_doc::Value::number).unwrap_or(f64::NAN) * 1.0e6).round() + 0.0;
        let mut cells: Vec<(String, String)> =
            row.cells.iter().map(|(name, c)| (name.as_str().to_owned(), number(c.value.as_ref()).to_string())).collect();
        cells.sort();
        (row.row_type.as_deref().unwrap_or_default().to_owned(), cells)
    })
    .collect()
}

/// A row of V103: the connector with `curved=1` and `style`, saved with its ends written `keys` (`exitX`, `exitY`, `entryX`, `entryY`) and `route`'s bends as waypoints; the
/// saved file opens with the same path.
#[track_caller]
fn row(style: &str, waypoints: &[(f64, f64)], a_at: (f64, f64), k: &str, route: &[(f64, f64)], keys: [Option<&str>; 4]) {
    let opened = reopen(&page(&format!("{style}curved=1;"), waypoints, Some(a_at), k));
    let (text, _) = save(&opened);
    let (connector, k_shape) = parts(&opened);
    let (id, k_id) = (format!("s{}", connector.id), format!("s{}", k_shape.id));
    assert_eq!((key_of(&text, &id, "edgeStyle"), key_of(&text, &id, "curved")), (Some("none".to_owned()), Some("1".to_owned())), "{text}");
    assert_eq!(shares(&text, &id), keys.map(|key| key.map(str::to_owned)), "{text}");
    let bends = &route[1..route.len() - 1];
    let written = written_waypoints(&text, &id, &k_id);
    let same = written.len() == bends.len() && written.iter().zip(bends).all(|(w, b)| (w.0 - b.0).abs() <= 0.5 && (w.1 - b.1).abs() <= 0.5);
    assert!(same, "{written:?} is not {bends:?}: {text}");
    assert_eq!(path_of(&reopen(&text)), path_of(&opened), "{text}");
}

#[test]
fn v103_an_end_whose_leg_runs_beside_the_centre_is_written_at_its_place() {
    let route = [(140.0, 100.0), (140.0, 240.0), (360.0, 240.0)];
    row("edgeStyle=orthogonalEdgeStyle;", &[(140.0, 240.0)], (100.0, 60.0), "", &route, [None, None, Some("0"), Some("0.25")]);
}

#[test]
fn v103_an_upright_leg_beside_the_centre_is_written_at_its_place() {
    let route = [(180.0, 80.0), (420.0, 80.0), (420.0, 230.0)];
    row("edgeStyle=orthogonalEdgeStyle;", &[(420.0, 80.0)], (100.0, 60.0), "", &route, [None, None, Some("0.75"), Some("0")]);
}

#[test]
fn v103_the_end_of_an_elbow_route_level_with_its_waypoint_is_written_at_its_place() {
    let route = [(180.0, 80.0), (270.0, 80.0), (270.0, 240.0), (360.0, 240.0)];
    row("edgeStyle=elbowEdgeStyle;", &[(270.0, 240.0)], (100.0, 60.0), "", &route, [None, None, Some("0"), Some("0.25")]);
}

#[test]
fn v103_both_ends_of_a_leg_beside_both_centres_are_written_at_their_places() {
    let route = [(410.0, 100.0), (410.0, 230.0)];
    row("edgeStyle=elbowEdgeStyle;", &[], (380.0, 60.0), "", &route, [Some("0.375"), Some("1"), Some("0.625"), Some("0")]);
}

#[test]
fn v103_an_end_moved_by_a_routing_centre_is_written_at_its_place() {
    let route = [(180.0, 80.0), (270.0, 80.0), (270.0, 260.0), (360.0, 260.0)];
    row("edgeStyle=entityRelationEdgeStyle;", &[], (100.0, 60.0), "routingCenterY=0.25;", &route, [None, None, Some("0"), Some("0.75")]);
}

#[test]
fn v103_legs_that_run_toward_the_centres_leave_both_ends_floating() {
    let route = [(180.0, 80.0), (400.0, 80.0), (400.0, 230.0)];
    row("edgeStyle=orthogonalEdgeStyle;", &[], (100.0, 60.0), "", &route, [None, None, None, None]);
}

#[test]
fn v103_a_curve_with_no_edge_style_leaves_both_ends_floating() {
    // The waypoint is on the line between the two centres, so the route has no bend there.
    let route = [(170.6, 100.0), (369.4, 230.0)];
    row("", &[(270.0, 165.0)], (100.0, 60.0), "", &route, [None, None, None, None]);
}
