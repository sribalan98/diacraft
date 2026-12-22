//! A drawn line is drawn on from either end, and an AutoConnect arrow let go on one ends loose, through
//! `Session::execute` as the window, the control channel and MCP call it. Lengths are paper inches on a Letter page at 1:1.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use serde_json::{Value as Json, json};

use crate::draw::pen::draw_tools::{first_page, flag, kinds, local, near, near_p, num_of, num0, on_page};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run, snapshot};

const END_CELLS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// A line from (2, 2) to (6, 2) inches.
fn the_line(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 2], [6, 2]]})))
}

/// A stroke with `tool` from the vertex `from` of shape `id`, going on from its `vertex`.
fn go_on(s: &mut Session, id: u32, tool: &str, vertex: &str, points: Json) -> Json {
    run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points, "continue": id, "vertex": vertex}))
}

fn label(s: &Session) -> Option<&str> {
    s.history().unwrap().next_undo_label()
}

fn assert_path(d: &Document, id: u32, want: &[(f64, f64)]) {
    let path = on_page(d, id);
    assert_eq!(path.len(), want.len(), "{path:?} for {want:?}");
    for (got, want) in path.iter().zip(want) {
        assert!(near_p(*got, *want), "{path:?} for {want:?}");
    }
}

/// How far `p` is from the polyline `path`.
fn off(p: (f64, f64), path: &[(f64, f64)]) -> f64 {
    path.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let length = dx * dx + dy * dy;
            let t = if length == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0) };
            (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
        })
        .fold(f64::MAX, f64::min)
}

// ---- the Pencil goes on from either end -------------------------------------------------------------------------------------

#[test]
fn d1d_v13_a_line_drawn_on_from_its_end_is_one_shape_with_a_box_and_the_step_is_add_segment() {
    let mut s = blank_session();
    let line = the_line(&mut s);
    let before = doc(&s).clone();
    go_on(&mut s, line, "pencil", "end", json!([[6, 2], [7, 3]]));
    let d = doc(&s);
    assert_eq!(d.page(1).unwrap().shapes.len(), 1, "one shape");
    assert_eq!(kinds(d, line), ["MoveTo", "LineTo", "LineTo"]);
    assert_path(d, line, &[(2.0, 2.0), (6.0, 2.0), (7.0, 3.0)]);
    for (name, want) in [("Width", 5.0), ("Height", 1.0), ("PinX", 4.5), ("PinY", 2.5), ("Angle", 0.0)] {
        assert!(near(num0(d, line, name), want), "{name}: {}", num0(d, line, name));
    }
    for name in END_CELLS {
        assert_eq!(local(d, line, name), None, "the 1-D Endpoints section is gone: {name}");
    }
    assert_eq!(label(&s), Some("Add Segment"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives back the line");
}

#[test]
fn d1d_v13_a_line_drawn_on_from_its_begin_has_the_new_place_as_its_move_and_the_step_is_add_segment() {
    let mut s = blank_session();
    let line = the_line(&mut s);
    let before = doc(&s).clone();
    let made = go_on(&mut s, line, "pencil", "start", json!([[2, 2], [1, 3]]));
    assert_eq!((made["id"].as_u64(), made["rows"].as_u64(), made["continued"].as_bool()), (Some(u64::from(line)), Some(3), Some(true)));
    let d = doc(&s);
    assert_eq!(d.page(1).unwrap().shapes.len(), 1, "one shape");
    assert_eq!(kinds(d, line), ["MoveTo", "LineTo", "LineTo"]);
    assert_path(d, line, &[(1.0, 3.0), (2.0, 2.0), (6.0, 2.0)]);
    for (name, want) in [("Width", 5.0), ("Height", 1.0), ("PinX", 3.5), ("PinY", 2.5), ("LocPinX", 2.5), ("LocPinY", 0.5), ("Angle", 0.0)] {
        assert!(near(num0(d, line, name), want), "{name}: {}", num0(d, line, name));
    }
    for name in END_CELLS {
        assert_eq!(local(d, line, name), None, "the 1-D Endpoints section is gone: {name}");
    }
    assert_eq!(flag(d, line, "NoFill"), 1.0, "still open");
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(label(&s), Some("Add Segment"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives back the line");
}

#[test]
fn a_stroke_of_two_segments_from_the_begin_comes_before_the_path_in_the_order_it_was_drawn_outward() {
    let mut s = blank_session();
    let line = the_line(&mut s);
    let leg = |from: (f64, f64), to: (f64, f64)| {
        (0..=10).map(move |i| [from.0 + (to.0 - from.0) * f64::from(i) / 10.0, from.1 + (to.1 - from.1) * f64::from(i) / 10.0])
    };
    let stroke: Vec<[f64; 2]> = leg((2.0, 2.0), (1.0, 2.0)).chain(leg((1.0, 2.0), (1.0, 3.0)).skip(1)).collect();
    go_on(&mut s, line, "pencil", "start", json!(stroke));
    let d = doc(&s);
    assert_eq!(kinds(d, line), ["MoveTo", "LineTo", "LineTo", "LineTo"]);
    assert_path(d, line, &[(1.0, 3.0), (1.0, 2.0), (2.0, 2.0), (6.0, 2.0)]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn every_tool_that_goes_on_draws_the_same_curve_from_the_begin_as_it_would_draw_alone() {
    let wave: Vec<[f64; 2]> = (0..=40).map(|i| [2.0 - f64::from(i) * 0.05, 2.0 + 0.3 * (f64::from(i) * 0.05 * std::f64::consts::PI).sin()]).collect();
    for (tool, points) in [("arc", json!([[2, 2], [1, 3]])), ("freeform", json!(wave)), ("line", json!([[2, 2], [1, 3]]))] {
        let mut alone = blank_session();
        let drawn = id_of(&run(&mut alone, "shape.draw", json!({"page": 1, "tool": tool, "points": points})));
        let curve = on_page(doc(&alone), drawn);
        let mut s = blank_session();
        let line = the_line(&mut s);
        go_on(&mut s, line, "pencil", "start", json!([[2, 2], [1.5, 2.5]]));
        let mut t = blank_session();
        let line = the_line(&mut t);
        go_on(&mut t, line, tool, "start", points);
        let d = doc(&t);
        let path = on_page(d, line);
        assert_eq!(check_session(&t), Ok(()));
        // The curve that was drawn outward from the vertex is part of the new path, every point of it, and the path holds nothing else but the line it joined.
        assert!(curve.iter().all(|p| off(*p, &path) < 0.02), "{tool}: the curve is on the path");
        assert!(
            path.iter().all(|p| off(*p, &curve) < 0.02 || (p.1 - 2.0).abs() < 1.0e-9 && p.0 >= 2.0 - 1.0e-9),
            "{tool}: the path is the curve and the line"
        );
        let first = path.first().copied().unwrap_or_default();
        let far = curve.last().copied().unwrap_or_default();
        assert!(near_p(first, far), "{tool}: the path begins at the far end of the stroke: {first:?} for {far:?}");
        assert_eq!(label(&t), Some("Add Segment"), "{tool}");
    }
}

#[test]
fn the_freeform_curve_from_the_begin_is_one_curve_row_before_the_line_and_the_arc_keeps_its_side() {
    let wave: Vec<[f64; 2]> = (0..=40).map(|i| [2.0 - f64::from(i) * 0.05, 2.0 + 0.3 * (f64::from(i) * 0.05 * std::f64::consts::PI).sin()]).collect();
    let mut s = blank_session();
    let line = the_line(&mut s);
    go_on(&mut s, line, "freeform", "start", json!(wave));
    assert_eq!(kinds(doc(&s), line), ["MoveTo", "NURBSTo", "LineTo"]);
    let mut a = blank_session();
    let line = the_line(&mut a);
    go_on(&mut a, line, "arc", "start", json!([[2, 2], [1, 3]]));
    assert_eq!(kinds(doc(&a), line), ["MoveTo", "ArcTo", "LineTo"]);
    // Drawn out from (2, 2) to (1, 3) the arc bows to the left of the way it went: toward the lower left of its chord.
    let path = on_page(doc(&a), line);
    let middle = path[path.len() / 4];
    assert!(middle.0 + middle.1 < 4.0 - 0.05, "the bow is on the lower left of the chord: {middle:?}");
}

#[test]
fn a_stroke_let_go_on_the_end_closes_a_path_that_went_on_from_the_begin() {
    let mut s = blank_session();
    let line = the_line(&mut s);
    let made = run(
        &mut s,
        "shape.draw",
        json!({"page": 1, "tool": "pencil", "points": [[2, 2], [1, 3], [6.02, 2.01]], "continue": line, "vertex": "start", "close": true}),
    );
    assert_eq!(made["closed"].as_bool(), Some(true));
    let d = doc(&s);
    assert_eq!(flag(d, line, "NoFill"), 0.0, "a closed shape is filled");
    let path = on_page(d, line);
    assert!(near_p(path[0], *path.last().unwrap()), "{path:?}");
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(label(&s), Some("Add Segment"));
}

#[test]
fn a_path_of_two_segments_goes_on_from_its_first_vertex_and_a_turned_shape_keeps_what_was_drawn_where_it_was() {
    let mut s = blank_session();
    let shape = the_line(&mut s);
    go_on(&mut s, shape, "line", "end", json!([[6, 2], [6, 4]]));
    assert_eq!(flag(doc(&s), shape, "NoFill"), 1.0);
    run(&mut s, "shape.rotate", json!({"ids": [shape], "by": 30}));
    let before = on_page(doc(&s), shape);
    let start = before[0];
    go_on(&mut s, shape, "line", "start", json!([[start.0, start.1], [start.0 - 1.0, start.1 + 2.0]]));
    let after = on_page(doc(&s), shape);
    assert_eq!(after.len(), 4, "{after:?}");
    assert!(near_p(after[0], (start.0 - 1.0, start.1 + 2.0)), "{after:?}");
    for (kept, was) in after[1..].iter().zip(&before) {
        assert!(near_p(*kept, *was), "{after:?} for {before:?}");
    }
    assert!(near(num_of(doc(&s), shape, "Angle"), 30.0_f64.to_radians()), "the shape keeps its turn");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn going_on_from_the_begin_of_a_glued_line_takes_its_glue_away_and_one_undo_gives_it_back() {
    let mut s = blank_session();
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6, "y": 6})));
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 3], [3, 3]]})));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": rectangle}}));
    let glued = doc(&s).clone();
    assert!(!glued_from(&glued, line).is_empty(), "the begin is glued");
    let begin = (num_of(&glued, line, "BeginX"), num_of(&glued, line, "BeginY"));
    go_on(&mut s, line, "line", "start", json!([[begin.0, begin.1], [begin.0, begin.1 + 2.0]]));
    let d = doc(&s);
    assert!(glued_from(d, line).is_empty(), "the Connect rows are gone with the ends");
    for name in END_CELLS.iter().chain(&["BegTrigger", "EndTrigger"]) {
        assert_eq!(local(d, line, name), None, "{name}");
    }
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &glued, "one Undo gives back the line with its glue");
}

#[test]
fn the_vertex_is_start_or_end_and_goes_with_continue_and_a_refused_call_changes_nothing() {
    let mut s = blank_session();
    let line = the_line(&mut s);
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 5], [3, 7]]}));
    for (params, needle) in [
        (json!({"page": 1, "tool": "line", "points": [[2, 2], [1, 3]], "vertex": "start"}), "give `continue` as well"),
        (json!({"page": 1, "tool": "line", "points": [[2, 2], [1, 3]], "continue": line, "vertex": "middle"}), "must be start or end"),
        (json!({"page": 1, "tool": "line", "points": [[2, 2], [1, 3]], "continue": line, "vertex": 3}), "must be text"),
        (json!({"page": 1, "tool": "line", "points": [[2, 2], [1, 3]], "continue": 2, "vertex": "start"}), "is closed"),
    ] {
        let before = snapshot(&s);
        let e = s.execute("shape.draw", &params).unwrap_err();
        assert!(e.to_string().contains(needle), "{params}: {e}");
        assert_eq!(snapshot(&s), before, "{params}: nothing changed");
    }
    // `end` is what is meant when nothing is said, and with a null.
    let mut t = blank_session();
    let line = the_line(&mut t);
    run(&mut t, "shape.draw", json!({"page": 1, "tool": "line", "points": [[6, 2], [7, 3]], "continue": line, "vertex": Json::Null}));
    assert_path(doc(&t), line, &[(2.0, 2.0), (6.0, 2.0), (7.0, 3.0)]);
}

#[test]
fn vertex_move_still_moves_either_end_of_a_line_and_keeps_it_one_dimensional() {
    let mut s = blank_session();
    let line = the_line(&mut s);
    let listing = run(&mut s, "shape.vertices", json!({"id": line}));
    let rows = listing["sections"][0]["rows"].as_array().unwrap().len();
    assert_eq!(rows, 2);
    run(&mut s, "shape.vertex_move", json!({"id": line, "section": 0, "row": 1, "x": 1, "y": 3}));
    let d = doc(&s);
    assert_eq!(kinds(d, line), ["MoveTo", "LineTo"]);
    assert!(near(num0(d, line, "BeginX"), 1.0) && near(num0(d, line, "BeginY"), 3.0), "the begin moved");
    assert_eq!(check_session(&s), Ok(()));
}

// ---- an AutoConnect arrow let go on a drawn line ------------------------------------------------------------------------------

/// A line from (2, 2) to (6, 2) and a rectangle of Basic Shapes centred at (4, 5), well above it. → the rectangle and the line.
fn rectangle_and_line(s: &mut Session) -> (u32, u32) {
    let line = the_line(s);
    let rectangle = id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 5})));
    (rectangle, line)
}

/// The cells of the page's `Connect` rows that start at shape `id`.
fn glued_from(d: &Document, id: u32) -> Vec<String> {
    d.pages.get(0).unwrap().connects.iter().filter(|c| c.from_sheet == id).filter_map(|c| c.from_cell.as_deref().map(str::to_owned)).collect()
}

fn assert_loose_end(d: &Document, connector: u32, at: (f64, f64)) {
    assert!(near_p((num_of(d, connector, "EndX"), num_of(d, connector, "EndY")), at), "the end is at {at:?}");
    for name in ["EndX", "EndY"] {
        assert_eq!(local(d, connector, name).and_then(|(formula, _)| formula), None, "{name} is a number");
    }
}

#[test]
fn d1d_v14_an_arrow_let_go_on_a_drawn_line_makes_a_connector_whose_end_is_a_place_on_the_line() {
    let mut s = blank_session();
    let (rectangle, line) = rectangle_and_line(&mut s);
    let before = doc(&s).clone();
    let made = run(&mut s, "connector.autoconnect", json!({"from": rectangle, "direction": "down", "to": line, "at": [4, 2]}));
    assert_eq!((made["created"].as_bool(), made["id"].as_u64()), (Some(false), Some(u64::from(line))));
    assert_eq!(made["end"], Json::Null, "the end is glued to nothing");
    let connector = u32::try_from(made["connector"].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    assert_eq!(d.page(1).unwrap().shapes.len(), 3, "one connector was made");
    assert_loose_end(d, connector, (4.0, 2.0));
    assert_eq!(glued_from(d, connector), ["BeginX"], "one Connect row, the begin's");
    let page = first_page(d);
    assert!(connection_points(d, page, line).is_empty(), "no point was made on the line");
    assert_eq!(label(&s), Some("Drop On Page"));
    assert_eq!(check_session(&s), Ok(()));
    // The line moved 1 inch down leaves the end where it was.
    run(&mut s, "shape.move", json!({"ids": [line], "dx": 0, "dy": -1}));
    assert_loose_end(doc(&s), connector, (4.0, 2.0));
    // One Undo takes the connector away and leaves the line as it was.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

#[test]
fn the_end_is_at_the_place_of_the_line_nearest_where_the_drag_was_let_go_or_nearest_the_arrow() {
    for (at, want) in
        [(Some(json!([5.5, 3.0])), (5.5, 2.0)), (Some(json!([9, 2])), (6.0, 2.0)), (Some(json!([0, 0])), (2.0, 2.0)), (None, (4.0, 2.0))]
    {
        let mut s = blank_session();
        let (rectangle, line) = rectangle_and_line(&mut s);
        let mut params = json!({"from": rectangle, "direction": "down", "to": line});
        if let Some(at) = &at {
            params["at"] = at.clone();
        }
        let made = run(&mut s, "connector.autoconnect", params);
        let connector = u32::try_from(made["connector"].as_u64().unwrap()).unwrap();
        assert_loose_end(doc(&s), connector, want);
    }
}

#[test]
fn a_connection_point_named_for_a_line_is_still_glued_to_and_a_shape_that_is_no_line_is_joined_as_before() {
    let mut s = blank_session();
    let (rectangle, line) = rectangle_and_line(&mut s);
    let other = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8, "y": 5})));
    let joined = run(&mut s, "connector.autoconnect", json!({"from": rectangle, "direction": "right", "to": other}));
    assert!(joined["end"]["id"] == json!(other), "glued to the shape: {joined}");
    assert_eq!(label(&s), Some("AutoConnect"));
    // The Connector tool's command still glues an end to a place on a line, a point made there.
    let added = run(&mut s, "connector.add", json!({"from": {"id": rectangle}, "to": {"id": line, "x": 4, "y": 2}}));
    let connector = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    assert_eq!(glued_from(doc(&s), connector).len(), 2, "both ends glued");
    assert!(!connection_points(doc(&s), first_page(doc(&s)), line).is_empty(), "a point was made on the line");
    // Naming a point and a place together, or a place with no shape, is refused in words.
    for params in [
        json!({"from": rectangle, "direction": "down", "to": line, "to_point": 0, "at": [4, 2]}),
        json!({"from": rectangle, "direction": "down", "at": [4, 2]}),
    ] {
        let before = snapshot(&s);
        let e = s.execute("connector.autoconnect", &params).unwrap_err();
        assert!(e.to_string().contains("`at`"), "{e}");
        assert_eq!(snapshot(&s), before);
    }
}

// ---- a drawing saved before opens as before ---------------------------------------------------------------------------------------------

#[test]
fn a_path_drawn_on_from_its_begin_and_a_loose_end_save_and_open_again_as_they_were() {
    let make = || {
        let mut s = blank_session();
        let (rectangle, line) = rectangle_and_line(&mut s);
        let other = the_line_at(&mut s, 8.0);
        go_on(&mut s, other, "pencil", "start", json!([[8, 2], [7, 3]]));
        let made = run(&mut s, "connector.autoconnect", json!({"from": rectangle, "direction": "down", "to": line, "at": [4, 2]}));
        (s, other, u32::try_from(made["connector"].as_u64().unwrap()).unwrap())
    };
    let (want, shape, connector) = make();
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx"] {
        let (mut saving, ..) = make();
        let path = dir.path(&format!("ends.{ext}"));
        run(&mut saving, "file.save_as", json!({"path": path}));
        let again = opened(&path);
        let (was, now) = (doc(&want), doc(&again));
        assert_eq!(kinds(now, shape), kinds(was, shape), "{ext}: the rows of the path drawn on");
        for (a, b) in on_page(was, shape).iter().zip(on_page(now, shape)) {
            assert!(near_p(*a, b), "{ext}: {a:?} for {b:?}");
        }
        assert_loose_end(now, connector, (4.0, 2.0));
        assert_eq!(glued_from(now, connector), ["BeginX"], "{ext}: one Connect row");
        assert_eq!(check_session(&again), Ok(()));
    }
}

/// A line from (`x`, 2) to (`x` + 4, 2) inches.
fn the_line_at(s: &mut Session, x: f64) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[x, 2], [x + 4.0, 2]]})))
}
