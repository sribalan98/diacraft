//! A draw.io elbow connector saved as a `.drawio` file opens with the route it had (M-OUT-REREAD, vectors
//!). Every page is built in code. Places are the file's own, in px with y down, read against the shape `k` whose centre is (400, 250).

use std::sync::Arc;

use diacraft_doc::{Document, Shape};
use diacraft_testkit::mxfile::{mxfile, plain_page};

use crate::io::formats::drawiofile::drawio_edge_glue::{edge, way};
use crate::io::formats::drawiofile::drawio_open::route_of;
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save};

const ELBOW: &str = "edgeStyle=elbowEdgeStyle;";
const ORTHOGONAL: &str = "edgeStyle=orthogonalEdgeStyle;";

/// The rows of V99 but the curved one.
const V99: [Row; 10] = [
    Row {
        style: "",
        waypoints: &[(270.0, 165.0), (420.0, 300.0)],
        a_at: Some((100.0, 60.0)),
        route: &[(180.0, 80.0), (270.0, 80.0), (270.0, 250.0), (360.0, 250.0)],
    },
    Row {
        style: "elbow=vertical;",
        waypoints: &[(270.0, 165.0), (300.0, 200.0)],
        a_at: Some((100.0, 60.0)),
        route: &[(140.0, 100.0), (140.0, 165.0), (400.0, 165.0), (400.0, 230.0)],
    },
    Row {
        style: "",
        waypoints: &[(270.0, 240.0), (60.0, 165.0), (420.0, 20.0)],
        a_at: Some((100.0, 60.0)),
        route: &[(180.0, 80.0), (270.0, 80.0), (270.0, 240.0), (360.0, 240.0)],
    },
    Row {
        style: "",
        waypoints: &[(420.0, 165.0), (270.0, 300.0)],
        a_at: Some((100.0, 60.0)),
        route: &[(180.0, 80.0), (420.0, 80.0), (420.0, 230.0)],
    },
    Row {
        style: "elbow=vertical;",
        waypoints: &[(60.0, 165.0), (270.0, 20.0)],
        a_at: Some((100.0, 60.0)),
        route: &[(100.0, 80.0), (60.0, 80.0), (60.0, 250.0), (360.0, 250.0)],
    },
    Row { style: "", waypoints: &[(270.0, 240.0), (420.0, 300.0)], a_at: Some((100.0, 215.0)), route: &[(180.0, 240.0), (360.0, 240.0)] },
    Row {
        style: "exitX=1;exitY=0.25;entryX=0;entryY=0.75;",
        waypoints: &[(270.0, 165.0), (300.0, 200.0)],
        a_at: Some((100.0, 60.0)),
        route: &[(180.0, 70.0), (270.0, 70.0), (270.0, 260.0), (360.0, 260.0)],
    },
    Row {
        style: "",
        waypoints: &[(270.0, 120.0), (300.0, 200.0)],
        a_at: None,
        route: &[(140.0, 80.0), (270.0, 80.0), (270.0, 250.0), (400.0, 250.0)],
    },
    Row { style: "", waypoints: &[(270.0, 120.0)], a_at: None, route: &[(140.0, 80.0), (270.0, 80.0), (270.0, 250.0), (400.0, 250.0)] },
    Row {
        style: "elbow=vertical;exitX=1;exitY=0.5;entryX=0;entryY=0.5;",
        waypoints: &[(270.0, 165.0)],
        a_at: Some((100.0, 60.0)),
        route: &[(180.0, 80.0), (180.0, 165.0), (360.0, 165.0), (360.0, 250.0)],
    },
];

/// A row of V99 but the curved one.
struct Row {
    style: &'static str,
    waypoints: &'static [(f64, f64)],
    a_at: Option<(f64, f64)>,
    route: &'static [(f64, f64)],
}

fn box_at(id: &str, style: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"80\" height=\"40\" as=\"geometry\"/></mxCell>"
    )
}

/// The page of `k` at (360, 230) with the keys `k`, of `a` at `a_at` when it has one, and of a connector with `style` through `waypoints`: from `a` to `k`, or else with free
/// ends at (140, 80) and (400, 250).
pub(crate) fn page(style: &str, waypoints: &[(f64, f64)], a_at: Option<(f64, f64)>, k: &str) -> String {
    let mut cells = box_at("k", k, 360.0, 230.0);
    let mut inside = if waypoints.is_empty() { String::new() } else { way(waypoints) };
    let (source, target) = match a_at {
        Some((x, y)) => {
            cells.push_str(&box_at("a", "", x, y));
            ("a", "k")
        }
        None => {
            inside.push_str("<mxPoint x=\"140\" y=\"80\" as=\"sourcePoint\"/><mxPoint x=\"400\" y=\"250\" as=\"targetPoint\"/>");
            ("", "")
        }
    };
    cells.push_str(&edge("e", style, source, target, &inside));
    mxfile(&[plain_page("Page-1", &cells)])
}

/// The connector of the page and the shape `k`, the first of the page.
pub(crate) fn parts(doc: &Document) -> (Arc<Shape>, Arc<Shape>) {
    let shapes = &doc.first_foreground_page().expect("a page").shapes;
    let connector = shapes.iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("a connector").clone();
    let k = shapes.iter().find(|s| !s.sheet.cells.contains_key("BeginX")).expect("the shape k").clone();
    (connector, k)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.5
}

/// Whether `b` lies on a level or an upright leg from `a` to `c`.
fn on_leg(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> bool {
    let between = |x: f64, from: f64, to: f64| x >= from.min(to) - 0.5 && x <= from.max(to) + 0.5;
    (near(a.0, b.0) && near(b.0, c.0) && between(b.1, a.1, c.1)) || (near(a.1, b.1) && near(b.1, c.1) && between(b.0, a.0, c.0))
}

/// The connector turns at these places and at no other.
#[track_caller]
pub(crate) fn turns_at(doc: &Document, want: &[(f64, f64)], what: &str) {
    let (connector, k) = parts(doc);
    let pin = |cell: &str| k.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).expect("a pin");
    let (cx, cy) = (pin("PinX"), pin("PinY"));
    let mut got: Vec<(f64, f64)> = Vec::new();
    for (x, y) in route_of(&connector) {
        let p = ((x - cx) * 100.0 + 400.0, 250.0 - (y - cy) * 100.0);
        if got.last().is_some_and(|&last| near(last.0, p.0) && near(last.1, p.1)) {
            continue;
        }
        while let [.., a, b] = got[..] {
            if on_leg(a, b, p) {
                got.pop();
            } else {
                break;
            }
        }
        got.push(p);
    }
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| near(g.0, w.0) && near(g.1, w.1)), "{what}: {got:?} is not {want:?}");
}

/// The page is opened with the route `want`, saved, and opened again with it. The saved text is returned with the connector's cell id.
#[track_caller]
pub(crate) fn saved(xml: &str, want: &[(f64, f64)], what: &str) -> (String, String) {
    let opened = reopen(xml);
    turns_at(&opened, want, &format!("{what}, opened"));
    let (text, _) = save(&opened);
    let id = format!("s{}", parts(&opened).0.id);
    turns_at(&reopen(&text), want, &format!("{what}, saved and opened"));
    (text, id)
}

#[test]
fn v99_a_saved_elbow_connector_is_orthogonal_and_opens_with_the_route_it_had() {
    for (n, row) in V99.iter().enumerate() {
        let xml = page(&format!("{ELBOW}{}", row.style), row.waypoints, row.a_at, "");
        let (text, id) = saved(&xml, row.route, &format!("row {n}"));
        assert_eq!(key_of(&text, &id, "edgeStyle").as_deref(), Some("orthogonalEdgeStyle"), "row {n}: {text}");
    }
}

/// The keys `exitX`, `exitY`, `entryX` and `entryY` of the connector `id`, and that each end's `Dx`, `Dy` and `Perimeter` are 0 when it has them.
#[track_caller]
pub(crate) fn shares(text: &str, id: &str) -> [Option<String>; 4] {
    for end in ["exit", "entry"] {
        if key_of(text, id, &format!("{end}X")).is_some() {
            for key in ["Dx", "Dy", "Perimeter"] {
                assert_eq!(key_of(text, id, &format!("{end}{key}")).as_deref(), Some("0"), "{end}{key}");
            }
        }
    }
    ["exitX", "exitY", "entryX", "entryY"].map(|key| key_of(text, id, key))
}

#[test]
fn an_elbow_route_with_waypoints_and_a_bend_leaves_the_ends_on_whole_shapes_floating_and_keeps_those_on_points() {
    // Rows 0 to 4 of V99 have a bend and ends glued to whole shapes; rows 6 and 9 glue their ends to points of the shapes.
    let none = [None, None, None, None];
    let cases = [
        (0, none),
        (1, none),
        (2, none),
        (3, none),
        (4, none),
        (6, [Some("1"), Some("0.25"), Some("0"), Some("0.75")]),
        (9, [Some("1"), Some("0.5"), Some("0"), Some("0.5")]),
    ];
    for (n, keys) in cases {
        let row = &V99[n];
        let (text, id) = saved(&page(&format!("{ELBOW}{}", row.style), row.waypoints, row.a_at, ""), row.route, &format!("row {n}"));
        assert_eq!(shares(&text, &id), keys.map(|k: Option<&str>| k.map(str::to_owned)), "row {n}: {text}");
    }
}

/// A row of V100: a connector from `a` at `a_at` to `k`, straight along `route`, saved with the ends written `keys` (`exitX`, `exitY`, `entryX`, `entryY`).
#[track_caller]
fn straight(style: &str, waypoints: &[(f64, f64)], a_at: (f64, f64), route: &[(f64, f64)], keys: [Option<&str>; 4]) {
    let (text, id) = saved(&page(style, waypoints, Some(a_at), ""), route, style);
    assert_eq!(shares(&text, &id), keys.map(|k| k.map(str::to_owned)), "{text}");
}

#[test]
fn v100_a_straight_elbow_route_beside_the_centres_is_written_with_fixed_ends() {
    let keys = [Some("0.375"), Some("1"), Some("0.625"), Some("0")];
    straight(ELBOW, &[], (380.0, 60.0), &[(410.0, 100.0), (410.0, 230.0)], keys);
}

#[test]
fn v100_a_straight_route_beside_one_centre_is_written_with_fixed_ends() {
    let keys = [Some("0.5"), Some("1"), Some("0.75"), Some("0")];
    straight(ELBOW, &[(420.0, 165.0)], (380.0, 60.0), &[(420.0, 100.0), (420.0, 230.0)], keys);
}

#[test]
fn v100_a_straight_vertical_elbow_route_beside_the_centres_is_written_with_fixed_ends() {
    let keys = [Some("1"), Some("0.375"), Some("0"), Some("0.625")];
    straight("edgeStyle=elbowEdgeStyle;elbow=vertical;", &[], (100.0, 240.0), &[(180.0, 255.0), (360.0, 255.0)], keys);
}

#[test]
fn v100_a_straight_route_through_the_centres_stays_floating() {
    straight(ORTHOGONAL, &[], (100.0, 230.0), &[(180.0, 250.0), (360.0, 250.0)], [None, None, None, None]);
}
