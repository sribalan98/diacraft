//! The Pencil drawing on from either end of a drawn line, in the window. The pointer is given to egui as a person's
//! would be, and what is checked is the document it changed through `shape.draw` with `continue` and `vertex`, one undo step.

use egui::Modifiers;
use serde_json::{Value, json};

use crate::edit::text::editing::{at, drag_with, edit_window, frame_of, shape_ids};
use crate::support::{Rest, Window, button, move_to, run_command};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-3
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The vertices of shape `id` as the page has them, in order.
fn path(w: &mut Window, id: u32) -> Vec<(f64, f64)> {
    let listing = w.state_mut().execute("shape.vertices", &json!({"id": id})).unwrap();
    let rows = listing["sections"][0]["rows"].as_array().unwrap().clone();
    rows.iter().map(|r| (r["x"].as_f64().unwrap(), r["y"].as_f64().unwrap())).collect()
}

fn assert_path(got: &[(f64, f64)], want: &[(f64, f64)]) {
    assert_eq!(got.len(), want.len(), "{got:?} for {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!(near(g.0, w.0) && near(g.1, w.1), "{got:?} for {want:?}");
    }
}

fn kinds(w: &Window, id: u32) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap();
    let section = diacraft_doc::SectionKey::new("Geometry", Some(0));
    let rows = diacraft_doc::Resolver::new(doc).effective_rows(&diacraft_doc::SheetRef::Shape(at), &section).unwrap();
    rows.iter().map(|r| r.row_type.as_deref().unwrap_or("").to_owned()).collect()
}

/// A line the Line tool draws from (2, 2) to (5, 2), selected, with the Pencil on.
fn pencil_on_a_line() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 2.0), (5.0, 2.0), Modifiers::NONE);
    let id = shape_ids(&w)[0];
    w.state_mut().select(&[id]);
    run_command(&mut w, "tool.pencil", json!({}));
    (w, id)
}

#[test]
fn a_drag_with_the_pencil_from_the_begin_of_a_drawn_line_draws_on_before_it_as_one_shape_in_one_step() {
    let (mut w, id) = pencil_on_a_line();
    let steps = w.state().session().history().map_or(0, |h| h.undo_len());
    // The press is on the begin vertex; the pointer goes up and to the left, and the stroke is shown going on from the begin before it is let go.
    let (from, to) = (at(&w, 2.0, 2.0), at(&w, 1.0, 3.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    let drawing = w.state().window_state()["drawing"].clone();
    assert_eq!(
        (drawing["continuing"].as_u64(), drawing["vertex"].as_str(), drawing["closing"].as_bool()),
        (Some(u64::from(id)), Some("start"), Some(false)),
        "{drawing}"
    );
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps, "nothing is sent while the button is down");
    button(&mut w, to, false);
    w.rest();
    assert_eq!(shape_ids(&w), vec![id], "still one shape");
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo", "LineTo"], "a shape with a box, no longer a line with two ends");
    assert_path(&path(&mut w, id), &[(1.0, 3.0), (2.0, 2.0), (5.0, 2.0)]);
    let (x, y, width, height) = frame_of(&w, id);
    assert!(
        near(x, 1.0) && near(y, 2.0) && near(width, 4.0) && near(height, 1.0),
        "the box grew to take the new segment in: {x} {y} {width} {height}"
    );
    assert_eq!(w.state().selection(), [id].as_slice());
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps + 1, "one step");
    assert_eq!(next_undo(&w).as_deref(), Some("Add Segment"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo"]);
    assert_path(&path(&mut w, id), &[(2.0, 2.0), (5.0, 2.0)]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drag_with_the_pencil_from_the_end_of_a_drawn_line_still_draws_on_after_it_and_the_step_is_add_segment() {
    let (mut w, id) = pencil_on_a_line();
    drag_with(&mut w, (5.03, 2.03), (6.0, 3.0), Modifiers::NONE);
    assert_eq!(shape_ids(&w), vec![id]);
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo", "LineTo"]);
    assert_path(&path(&mut w, id), &[(2.0, 2.0), (5.0, 2.0), (6.0, 3.0)]);
    assert_eq!(next_undo(&w).as_deref(), Some("Add Segment"));
}

#[test]
fn a_drag_from_the_begin_let_go_over_the_end_closes_the_path_and_it_takes_the_fill() {
    let (mut w, id) = pencil_on_a_line();
    let (from, to) = (at(&w, 2.0, 2.0), at(&w, 5.03, 2.03));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for (x, y) in [(1.5, 3.0), (3.5, 4.0), (5.0, 3.0)] {
        let spot = at(&w, x, y);
        move_to(&mut w, spot);
    }
    move_to(&mut w, to);
    assert_eq!(w.state().window_state()["drawing"]["closing"], json!(true), "the preview says it will close");
    button(&mut w, to, false);
    w.rest();
    let shape = path(&mut w, id);
    assert!(near(shape[0].0, shape[shape.len() - 1].0) && near(shape[0].1, shape[shape.len() - 1].1), "closed: {shape:?}");
    assert_eq!(next_undo(&w).as_deref(), Some("Add Segment"));
}

#[test]
fn the_first_vertex_of_a_path_of_more_than_one_segment_is_still_dragged_with_the_pencil() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = {
        let answer = w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[4, 3], [6, 3]]})).unwrap();
        u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
    };
    w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[6, 3], [6, 4]], "continue": id})).unwrap();
    w.state_mut().select(&[id]);
    run_command(&mut w, "tool.pencil", json!({}));
    drag_with(&mut w, (4.0, 3.0), (3.0, 2.0), Modifiers::NONE);
    assert_eq!(shape_ids(&w), vec![id], "no new shape");
    assert_eq!(next_undo(&w).as_deref(), Some("Move Vertex"));
    assert_path(&path(&mut w, id), &[(3.0, 2.0), (6.0, 3.0), (6.0, 4.0)]);
}

#[test]
fn a_press_that_is_on_neither_end_of_a_drawn_line_draws_a_new_shape() {
    let (mut w, id) = pencil_on_a_line();
    drag_with(&mut w, (8.0, 6.0), (9.0, 7.0), Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), 2, "a new shape: {:?}", shape_ids(&w));
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo"], "the line is as it was");
    let state: Value = w.state().window_state()["drawing"].clone();
    assert!(state.is_null() || state["continuing"].is_null(), "{state}");
}
