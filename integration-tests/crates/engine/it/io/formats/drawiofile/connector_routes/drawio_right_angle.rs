//! A connector that draws at right angles is saved to `.drawio` as `edgeStyle=orthogonalEdgeStyle`, and one that draws straight as `edgeStyle=none`
//! (M-OUT-REREAD). What a connector draws is its own `ShapeRouteStyle` or, where that is 0, the page's `RouteStyle`;
//! `ConLineRouteExt` 1 is the mark of the Connectors menu on a right-angle and on a straight connector alike, and 2 a curved one. Every file is built in code and
//! opened with `file.open`; every drawing saved is read back with the draw.io reader and the engine's finish.

use serde_json::json;

use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::io::formats::drawiofile::drawio_edge_glue::{connects_of, doc, drawn, edge, ids_in_order, near, opened, vtx, way};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save};
use crate::{blank_session, run};

/// The style of a right-angle connector of a file, with its corners square.
const RIGHT_ANGLE: &str = "edgeStyle=orthogonalEdgeStyle;rounded=0;";
const GLUE_BEGIN: &str = "exitX=1;exitY=0.5;exitDx=0;exitDy=0;";
const GLUE_END: &str = "entryX=0;entryY=0.5;entryDx=0;entryDy=0;";

/// How many connectors `file_cells` has, and what each is: both ends glued to a point, one end glued and one floating, the other end glued and one floating, both floating, one with
/// waypoints, and one that is straight.
const KINDS: [&str; 6] = ["both glued", "begin glued", "end glued", "both floating", "waypoints", "straight"];

/// Which ends of each of [`KINDS`] float (no exit or entry key in the file): the begin, the end. Such an end is saved at its place with exit or entry keys.
const FLOATS: [(bool, bool); 6] = [(false, false), (false, true), (true, false), (true, true), (false, true), (true, true)];

/// The place of the connector with waypoints in [`KINDS`]. Its floating end is saved floating, where the floating ends of the others are saved at their places.
const WAYPOINTS: usize = 4;

/// The first connector's place in the page's order: after the twelve shapes.
const SHAPES: usize = 12;

// ------------------------------------------------------------------------------------------------------------------------------------------------ routes with no bend

/// What a save and an open again did to the last connector of the page `cells` make.
struct Trip {
    /// Its corners as opened and as opened again, collapsed to the corners.
    was: Drawn,
    is: Drawn,
    /// The file saved from the first, and the connector's id in it.
    xml: String,
    id: u32,
    /// The part of the shape that its begin and its end are glued to when opened again: 3 is the whole shape, 100 and more a point.
    parts: [Option<u32>; 2],
}

/// The corners of a connector's drawn path, in px.
type Drawn = Vec<(f64, f64)>;

/// A shape's place and size in px.
type Placed = ((f64, f64), (f64, f64));

/// Pair `k` of shapes (one above the other's left, 100 by 50 px each) and the connector between them, kind `k` of [`KINDS`], on a page of 850 by 1100 px.
#[expect(clippy::cast_precision_loss, reason = "the connector kinds are a small count, exact in f64")]
fn file_cells() -> String {
    let (mut shapes, mut edges) = (String::new(), String::new());
    for (k, _) in KINDS.iter().enumerate() {
        let y = 20.0 + 170.0 * k as f64;
        let (a, b) = (format!("a{k}"), format!("b{k}"));
        shapes.push_str(&vtx(&a, 20.0, y));
        shapes.push_str(&vtx(&b, 400.0, y + 60.0));
        let (style, inside) = match k {
            0 => (format!("{RIGHT_ANGLE}{GLUE_BEGIN}{GLUE_END}"), String::new()),
            1 => (format!("{RIGHT_ANGLE}{GLUE_BEGIN}"), String::new()),
            2 => (format!("{RIGHT_ANGLE}{GLUE_END}"), String::new()),
            3 => (RIGHT_ANGLE.to_owned(), String::new()),
            4 => (format!("{RIGHT_ANGLE}{GLUE_BEGIN}"), way(&[(260.0, y + 25.0), (260.0, y + 85.0)])),
            _ => ("rounded=0;".to_owned(), String::new()),
        };
        edges.push_str(&edge(&format!("e{k}"), &style, &a, &b, &inside));
    }
    format!("{shapes}{edges}")
}

/// The corners of a path: its points less the repeats and the middles of straight runs.
fn corners(path: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for &p in path {
        if out.last().is_some_and(|q| (q.0 - p.0).abs() < 0.01 && (q.1 - p.1).abs() < 0.01) {
            continue;
        }
        while out.len() >= 2 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            if ((b.0 - a.0) * (p.1 - b.1) - (b.1 - a.1) * (p.0 - b.0)).abs() < 0.01 {
                out.pop();
            } else {
                break;
            }
        }
        out.push(p);
    }
    out
}

/// Whether every leg of `path` is level or upright.
fn square(path: &[(f64, f64)]) -> bool {
    path.windows(2).all(|w| (w[0].0 - w[1].0).abs() < 0.01 || (w[0].1 - w[1].1).abs() < 0.01)
}

/// The connectors of the page of `d` in the order of `KINDS`.
fn connectors(d: &diacraft_doc::Document) -> Vec<u32> {
    let ids = ids_in_order(d);
    assert_eq!(ids.len(), SHAPES + KINDS.len(), "twelve shapes and the connectors: {ids:?}");
    ids[SHAPES..].to_vec()
}

/// The part of the shape that the end cell `cell` ("BeginX" or "EndX") of connector `id` is glued to, as its `Connect` row says: 3 for the whole shape, 100 and more for a point.
fn part_of(d: &diacraft_doc::Document, id: u32, cell: &str) -> Option<u32> {
    connects_of(d, id).iter().find(|c| c.from_cell.as_deref() == Some(cell)).and_then(|c| c.to_part)
}

fn edge_style(xml: &str, id: u32) -> Option<String> {
    key_of(xml, &format!("s{id}"), "edgeStyle")
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a file's right angles

#[test]
fn every_right_angle_connector_of_a_drawio_file_is_saved_as_orthogonal_edge_style_and_a_straight_one_as_none() {
    let (s, _dir) = opened(&file_cells());
    let opened = doc(&s);
    let ids = connectors(opened);
    // The file's connectors are what the test says: the right-angle ones draw at right angles, the straight one does not.
    for (k, &id) in ids.iter().enumerate().take(KINDS.len() - 1) {
        assert!(square(&drawn(opened, id)), "{}: {:?}", KINDS[k], drawn(opened, id));
    }
    let (xml, saved) = save(opened);
    for (k, &id) in ids.iter().enumerate() {
        let want = if k == KINDS.len() - 1 { "none" } else { "orthogonalEdgeStyle" };
        assert_eq!(edge_style(&xml, id).as_deref(), Some(want), "{}", KINDS[k]);
    }
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_route_cut"), "{:?}", saved.written.notes);
}

#[test]
fn a_right_angle_connector_of_a_drawio_file_reopens_with_the_same_legs_and_is_saved_as_right_angle_again() {
    let (s, _dir) = opened(&file_cells());
    let opened = doc(&s);
    let (xml, _) = save(opened);
    let back = reopen(&xml);
    let (before, after) = (connectors(opened), connectors(&back));
    for (k, (&was, &is)) in before.iter().zip(&after).enumerate().take(KINDS.len() - 1) {
        let (was_path, is_path) = (corners(&drawn(opened, was)), corners(&drawn(&back, is)));
        let what = format!("{}: {was_path:?} against {is_path:?}", KINDS[k]);
        // No leg is slanted, and every corner is where it was, the floating ends and the bends next to them too (a floating end is saved at its place).
        assert!(square(&is_path), "a leg is slanted, {what}");
        assert_eq!(is_path.len(), was_path.len(), "the path has the same corners, {what}");
        for (i, (was_corner, is_corner)) in was_path.iter().zip(&is_path).enumerate() {
            near(*is_corner, *was_corner, 0.5, &format!("corner {i}, {what}"));
        }
    }
    // Saved again, it is the same file's connectors: right angles, and the straight one straight.
    let (again, _) = save(&back);
    for (k, &id) in after.iter().enumerate() {
        let want = if k == KINDS.len() - 1 { "none" } else { "orthogonalEdgeStyle" };
        assert_eq!(edge_style(&again, id).as_deref(), Some(want), "{}", KINDS[k]);
    }
}

#[test]
fn a_floating_end_of_a_right_angle_connector_reopens_glued_to_a_point_where_diacraft_drew_it() {
    let (s, _dir) = opened(&file_cells());
    let opened = doc(&s);
    let back = reopen(&save(opened).0);
    let (before, after) = (connectors(opened), connectors(&back));
    for (k, (&was, &is)) in before.iter().zip(&after).enumerate().take(KINDS.len() - 1).filter(|(k, _)| *k != WAYPOINTS) {
        let (begin_floats, end_floats) = FLOATS[k];
        for (floats, cell) in [(begin_floats, "BeginX"), (end_floats, "EndX")] {
            // The file's floating end is glued to the whole of its shape; saved and opened again it is glued to a point of it.
            let (was_part, is_part) = (part_of(opened, was, cell), part_of(&back, is, cell));
            assert_eq!(was_part == Some(3), floats, "{}: the {cell} of the file", KINDS[k]);
            assert!(is_part.is_some_and(|p| p >= 100), "{}: the {cell} is glued to a point, not {is_part:?}", KINDS[k]);
        }
        let (was_path, is_path) = (drawn(opened, was), drawn(&back, is));
        near(is_path[0], was_path[0], 0.5, &format!("{}: its begin", KINDS[k]));
        near(is_path[is_path.len() - 1], was_path[was_path.len() - 1], 0.5, &format!("{}: its end", KINDS[k]));
    }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the connector kinds are a small count, exact in f64")]
fn a_floating_end_of_a_right_angle_connector_is_saved_at_its_point_with_exit_and_entry_keys() {
    let (s, _dir) = opened(&file_cells());
    let opened = doc(&s);
    let (xml, saved) = save(opened);
    let ids = connectors(opened);
    let key = |id: u32, name: &str| key_of(&xml, &format!("s{id}"), name);
    let number = |id: u32, name: &str| key(id, name).map(|v| v.parse::<f64>().unwrap_or_else(|_| panic!("{name} is not a number: {v}")));
    for (k, &id) in ids.iter().enumerate().take(KINDS.len() - 1).filter(|(k, _)| *k != WAYPOINTS) {
        let y = 20.0 + 170.0 * k as f64;
        let path = drawn(opened, id);
        let (first, last) = (path[0], path[path.len() - 1]);
        // The box of the shape each end is glued to: `a` at (20, y), `b` at (400, y + 60), 100 by 50 px.
        for (names, end, box_at) in [
            (["exitX", "exitY", "exitDx", "exitDy", "exitPerimeter"], first, (20.0, y)),
            (["entryX", "entryY", "entryDx", "entryDy", "entryPerimeter"], last, (400.0, y + 60.0)),
        ] {
            let (x, y) = (number(id, names[0]), number(id, names[1]));
            let what = format!("{}: {} of {k}", KINDS[k], names[0]);
            let (x, y) = (x.unwrap_or_else(|| panic!("no key, {what}")), y.unwrap_or_else(|| panic!("no key, {what}")));
            assert!(
                (x * 100.0 + box_at.0 - end.0).abs() < 0.5 && (y * 50.0 + box_at.1 - end.1).abs() < 0.5,
                "{what}: the share ({x}, {y}) is not the end {end:?}"
            );
            assert_eq!(number(id, names[2]), Some(0.0), "{what}: no offset");
            assert_eq!(number(id, names[3]), Some(0.0), "{what}: no offset");
            assert_eq!(number(id, names[4]), Some(0.0), "{what}: kept where it is, not moved to the outline");
        }
    }
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_glue_dropped"), "{:?}", saved.written.notes);
}

#[test]
fn the_floating_end_of_a_right_angle_connector_with_waypoints_is_saved_floating_and_reopens_glued_to_the_whole_shape() {
    let (s, _dir) = opened(&file_cells());
    let opened = doc(&s);
    let (xml, _) = save(opened);
    let back = reopen(&xml);
    let (was, is) = (connectors(opened)[WAYPOINTS], connectors(&back)[WAYPOINTS]);
    let key = |name: &str| key_of(&xml, &format!("s{was}"), name);
    assert!(key("exitX").is_some(), "the begin that the file fixes keeps its point");
    for name in ["entryX", "entryY", "entryDx", "entryDy", "entryPerimeter"] {
        assert_eq!(key(name), None, "{name}");
    }
    assert_eq!(part_of(&back, is, "EndX"), Some(3), "it is glued to the whole shape again");
    let (was_path, is_path) = (drawn(opened, was), drawn(&back, is));
    near(is_path[is_path.len() - 1], was_path[was_path.len() - 1], 0.5, "its end");
}

#[test]
fn a_right_angle_loop_of_a_drawio_file_keeps_its_ends_at_their_places() {
    // A loop is read as a route set by hand with waypoints or without, and is saved with its ends at their places either way.
    for (what, inside) in [("no waypoint", String::new()), ("two waypoints", way(&[(200.0, 45.0), (200.0, 150.0)]))] {
        let t = trip(&format!("{}{}", vtx("a", 20.0, 20.0), edge("e", RIGHT_ANGLE, "a", "a", &inside)));
        assert!(t.was.len() > 2, "{what}: it has bends, {:?}", t.was);
        for name in ["exitX", "entryX"] {
            assert!(key_of(&t.xml, &format!("s{}", t.id), name).is_some(), "{what}: no {name}");
        }
    }
}

#[test]
fn a_straight_connector_of_a_drawio_file_has_no_exit_or_entry_key_on_a_floating_end() {
    // Only the right-angle connector is pinned: a straight one is a line from one end to the other, which has no leg to jog.
    let (s, _dir) = opened(&file_cells());
    let opened = doc(&s);
    let (xml, _) = save(opened);
    let straight = *connectors(opened).last().expect("the straight connector");
    for name in ["exitX", "exitY", "entryX", "entryY"] {
        assert_eq!(key_of(&xml, &format!("s{straight}"), name), None, "{name}");
    }
}

#[test]
fn a_straight_connector_of_a_drawio_file_stays_straight_through_a_save() {
    let (s, _dir) = opened(&file_cells());
    let opened = doc(&s);
    let straight = *connectors(opened).last().expect("the straight connector");
    let was = drawn(opened, straight);
    assert_eq!(was.len(), 2, "one slanted leg: {was:?}");
    let (xml, _) = save(opened);
    assert_eq!(edge_style(&xml, straight).as_deref(), Some("none"));
    let back = reopen(&xml);
    let is = drawn(&back, *connectors(&back).last().expect("the straight connector"));
    assert_eq!(is.len(), 2, "still one leg: {is:?}");
    near(is[0], was[0], 0.5, "its begin");
    near(is[1], was[1], 0.5, "its end");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ DiaCraft's own

/// Two rectangles, 4 in apart and one up, and a connector between their middles: → the session and the connector's id.
fn two_boxes() -> (diacraft_engine::Session, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 8.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.0, 5.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    (s, c)
}

/// The saved style of connector `c` of the session.
fn saved_style(s: &diacraft_engine::Session, c: u32) -> String {
    edge_style(&save(doc(s)).0, c).expect("an edgeStyle key")
}

#[test]
fn a_right_angle_connector_made_in_diacraft_is_saved_as_orthogonal_edge_style() {
    // A new connector follows the page's style, which is right angle by default.
    let (mut s, c) = two_boxes();
    assert_eq!(saved_style(&s, c), "orthogonalEdgeStyle", "a new connector");
    // The Connectors menu's Right Angle writes `ShapeRouteStyle` 1 and `ConLineRouteExt` 1 on it.
    run(&mut s, "connector.style", json!({"style": "right_angle", "ids": [c]}));
    assert_eq!(saved_style(&s, c), "orthogonalEdgeStyle", "right angle from the menu");
    // A routing style with a direction draws at right angles.
    run(&mut s, "connector.style", json!({"style": "flowchart", "ids": [c]}));
    assert_eq!(saved_style(&s, c), "orthogonalEdgeStyle", "a flowchart style");
    // What is written is a route at right angles: it has bends.
    assert!(square(&drawn(doc(&s), c)) && drawn(doc(&s), c).len() > 2, "{:?}", drawn(doc(&s), c));
}

#[test]
fn a_straight_connector_made_in_diacraft_is_saved_as_none_and_a_curved_one_as_curved() {
    let (mut s, c) = two_boxes();
    run(&mut s, "connector.style", json!({"style": "straight", "ids": [c]}));
    assert_eq!(saved_style(&s, c), "none", "straight from the menu");
    run(&mut s, "connector.style", json!({"style": "centre_to_centre", "ids": [c]}));
    assert_eq!(saved_style(&s, c), "none", "centre to centre");
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    let xml = save(doc(&s)).0;
    assert_eq!(edge_style(&xml, c).as_deref(), Some("none"), "curved");
    assert_eq!(key_of(&xml, &format!("s{c}"), "curved").as_deref(), Some("1"), "curved");
}

#[test]
fn a_connector_that_follows_a_page_that_is_straight_is_saved_as_none() {
    // The page's style is straight; the new connector's own cells are 0 and follow it.
    let mut s = blank_session();
    run(&mut s, "connector.style", json!({"style": "straight"}));
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 8.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.0, 5.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    assert_eq!(drawn(doc(&s), c).len(), 2, "it draws straight: {:?}", drawn(doc(&s), c));
    assert_eq!(saved_style(&s, c), "none");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ other places for an end

/// A shape cell of 100 by 50 px or `w` by `h`, with its `style`.
fn sized(id: &str, (x, y): (f64, f64), (w, h): (f64, f64), style: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// The last shape of the page `cells` make, which is its one connector, and the drawing of it before and after a save and an open again.
fn round_trip(cells: &str) -> (Drawn, Drawn) {
    let (s, _dir) = opened(cells);
    let opened = doc(&s);
    let was = *ids_in_order(opened).last().expect("the connector");
    let back = reopen(&save(opened).0);
    let is = *ids_in_order(&back).last().expect("the connector");
    (drawn(opened, was), drawn(&back, is))
}

#[test]
fn a_floating_end_on_a_turned_or_a_round_shape_reopens_where_it_was() {
    for (what, style) in [("a turned shape", "rotation=30;"), ("an ellipse", "ellipse;"), ("a shape turned to a quarter", "rotation=90;")] {
        let cells = format!(
            "{}{}{}",
            vtx("a", 20.0, 20.0),
            sized("b", (400.0, 80.0), (100.0, 50.0), style),
            edge("e", &format!("{RIGHT_ANGLE}{GLUE_BEGIN}"), "a", "b", "")
        );
        let (was, is) = round_trip(&cells);
        let (was, is) = (corners(&was), corners(&is));
        assert!(square(&is), "{what}: a leg is slanted: {is:?}");
        assert_eq!(is.len(), was.len(), "{what}: {was:?} against {is:?}");
        for (i, (a, b)) in was.iter().zip(&is).enumerate() {
            near(*b, *a, 0.5, &format!("{what}: corner {i} of {was:?} against {is:?}"));
        }
    }
}

#[test]
fn a_floating_end_of_a_straight_or_a_curved_connector_reopens_where_it_was() {
    // The rule names the right-angle connector; this holds that the other two need nothing of the same: the ends of a line between a large shape and a small one are where they were.
    let bends = way(&[(260.0, 45.0), (260.0, 150.0)]);
    for (what, style, inside) in
        [("straight", "rounded=0;", ""), ("curved", "curved=1;rounded=0;", ""), ("a straight one with bends", "rounded=0;", bends.as_str())]
    {
        let cells = format!("{}{}{}", vtx("a", 20.0, 20.0), sized("b", (400.0, 140.0), (40.0, 20.0), ""), edge("e", style, "a", "b", inside));
        let (was, is) = round_trip(&cells);
        assert!(!was.is_empty() && !is.is_empty(), "{what}");
        near(is[0], was[0], 0.5, &format!("{what}: its begin"));
        near(is[is.len() - 1], was[was.len() - 1], 0.5, &format!("{what}: its end"));
    }
}

fn trip(cells: &str) -> Trip {
    let (s, _dir) = opened(cells);
    let opened = doc(&s);
    let id = *ids_in_order(opened).last().expect("the connector");
    let (xml, _) = save(opened);
    let back = reopen(&xml);
    let back_id = *ids_in_order(&back).last().expect("the connector");
    Trip {
        was: corners(&drawn(opened, id)),
        is: corners(&drawn(&back, back_id)),
        parts: [part_of(&back, back_id, "BeginX"), part_of(&back, back_id, "EndX")],
        xml,
        id,
    }
}

/// A connector of `style` from shape `a` to shape `b`, with `inside` in its geometry: the cells of a page.
fn between(a: Placed, b: Placed, style: &str, inside: &str) -> String {
    format!("{}{}{}", sized("a", a.0, a.1, ""), sized("b", b.0, b.1, ""), edge("e", style, "a", "b", inside))
}

/// Two shapes of 100 by 50 px, the second `dx` and `dy` px from the first, which is at (20, 20).
fn equal(dx: f64, dy: f64) -> (Placed, Placed) {
    (((20.0, 20.0), (100.0, 50.0)), ((20.0 + dx, 20.0 + dy), (100.0, 50.0)))
}

/// Right-angle connectors that DiaCraft draws as one level or upright leg: the centres of their shapes are on the leg's line. Each is (what it is, its cells, which of its ends float).
fn no_bend_cases() -> Vec<(&'static str, String, [bool; 2])> {
    let (level_a, level_b) = equal(380.0, 0.0);
    let (upright_a, upright_b) = equal(0.0, 180.0);
    let ellipse = |id: &str, x: f64| sized(id, (x, 20.0), (100.0, 50.0), "ellipse;");
    vec![
        ("level, both ends float", between(level_a, level_b, RIGHT_ANGLE, ""), [true, true]),
        ("upright, both ends float", between(upright_a, upright_b, RIGHT_ANGLE, ""), [true, true]),
        (
            "a tall shape and a small one, centres level",
            between(((20.0, 0.0), (100.0, 200.0)), ((400.0, 90.0), (100.0, 20.0)), RIGHT_ANGLE, ""),
            [true, true],
        ),
        ("a waypoint on the line", between(level_a, level_b, RIGHT_ANGLE, &way(&[(260.0, 45.0)])), [true, true]),
        ("ellipses", format!("{}{}{}", ellipse("a", 20.0), ellipse("b", 400.0), edge("e", RIGHT_ANGLE, "a", "b", "")), [true, true]),
        ("begin fixed at the middle, end floats", between(level_a, level_b, &format!("{RIGHT_ANGLE}{GLUE_BEGIN}"), ""), [false, true]),
    ]
}

/// Right-angle connectors that DiaCraft draws with bends, each with floating ends, whatever the shapes (the shapes' centres are not on one line).
fn bend_cases() -> Vec<(&'static str, String, [bool; 2])> {
    let (ten_a, ten_b) = equal(380.0, 10.0);
    let (thirty_a, thirty_b) = equal(380.0, 30.0);
    let (overlap_a, overlap_b) = equal(40.0, 180.0);
    let (level_a, level_b) = equal(380.0, 0.0);
    let tall = ((20.0, 0.0), (100.0, 200.0));
    let low = ((400.0, 120.0), (100.0, 20.0));
    vec![
        ("a tall shape and a small one low on its side", between(tall, low, RIGHT_ANGLE, ""), [true, true]),
        ("ten px off", between(ten_a, ten_b, RIGHT_ANGLE, ""), [true, true]),
        ("thirty px off", between(thirty_a, thirty_b, RIGHT_ANGLE, ""), [true, true]),
        ("upright, the shapes overlap in x", between(overlap_a, overlap_b, RIGHT_ANGLE, ""), [true, true]),
        (
            "begin fixed low on a level pair",
            between(level_a, level_b, &format!("{RIGHT_ANGLE}exitX=1;exitY=0.2;exitDx=0;exitDy=0;"), ""),
            [false, true],
        ),
        (
            "end fixed low on a level pair",
            between(level_a, level_b, &format!("{RIGHT_ANGLE}entryX=0;entryY=0.2;entryDx=0;entryDy=0;"), ""),
            [true, false],
        ),
        ("begin fixed low on a tall shape", between(tall, low, &format!("{RIGHT_ANGLE}exitX=1;exitY=0.8;exitDx=0;exitDy=0;"), ""), [false, true]),
    ]
}

#[test]
fn a_right_angle_connector_with_no_bend_keeps_the_floating_ends_that_reopen_in_place() {
    // Without the pin these reopen where they were (measured): the line from a shape's centre toward the other end is the leg itself. They stay floating in draw.io.
    for (what, cells, floats) in no_bend_cases() {
        let t = trip(&cells);
        assert_eq!(t.was.len(), 2, "{what}: one leg, {:?}", t.was);
        assert_eq!(t.is.len(), 2, "{what}: one leg again, {:?}", t.is);
        near(t.is[0], t.was[0], 0.5, &format!("{what}: its begin"));
        near(t.is[1], t.was[1], 0.5, &format!("{what}: its end"));
        for (float, (exit, entry, part)) in floats.iter().zip([("exitX", "exitY", t.parts[0]), ("entryX", "entryY", t.parts[1])]) {
            let (x, y) = (key_of(&t.xml, &format!("s{}", t.id), exit), key_of(&t.xml, &format!("s{}", t.id), entry));
            if *float {
                assert_eq!((x, y), (None, None), "{what}: a floating end has no place in the file");
                assert_eq!(part, Some(3), "{what}: it is glued to the whole shape again");
            } else {
                assert!(x.is_some() && y.is_some(), "{what}: a fixed end keeps its place");
            }
        }
    }
}

#[test]
fn a_right_angle_connector_with_bends_reopens_with_every_corner_where_it_was() {
    for (what, cells, floats) in bend_cases() {
        let t = trip(&cells);
        assert!(t.was.len() > 2, "{what}: it has bends, {:?}", t.was);
        assert!(square(&t.is), "{what}: a leg is slanted, {:?}", t.is);
        assert_eq!(t.is.len(), t.was.len(), "{what}: {:?} against {:?}", t.was, t.is);
        for (i, (was, is)) in t.was.iter().zip(&t.is).enumerate() {
            near(*is, *was, 0.5, &format!("{what}: corner {i}"));
        }
        for (float, (key, part)) in floats.iter().zip(["exitX", "entryX"].into_iter().zip(t.parts)) {
            if *float {
                assert!(key_of(&t.xml, &format!("s{}", t.id), key).is_some(), "{what}: a floating end is saved at its place ({key})");
                assert!(part.is_some_and(|p| p >= 100), "{what}: and read back glued to a point, not {part:?}");
            }
        }
    }
}
