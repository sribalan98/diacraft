//! The ghost of a move goes only where the release puts each shape, and a
//! sizing handle that a size lock holds takes no press. The pointer is given to egui as a person's would be; what is
//! checked is what the last frame painted, the preview of the drag, the cursor and the drawing the release leaves.

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::Tokens;
use egui::{CursorIcon, Modifiers, Pos2, Rect, Shape};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, edit_window, frame_of, hold};
use crate::support::{Rest, Window, button, fast_window_with, move_to, run_command};

// ---- sizing handles that a size lock holds ----------------------------------------------------------------------------------------------------------------------

const RESIZES: [CursorIcon; 4] = [CursorIcon::ResizeVertical, CursorIcon::ResizeHorizontal, CursorIcon::ResizeNwSe, CursorIcon::ResizeNeSw];

/// The eight handles of a box 2 by 1 inches with its middle at (4, 5): their name, and the place.
const HANDLES: [(&str, (f64, f64)); 8] = [
    ("n", (4.0, 5.5)),
    ("s", (4.0, 4.5)),
    ("e", (5.0, 5.0)),
    ("w", (3.0, 5.0)),
    ("ne", (5.0, 5.5)),
    ("nw", (3.0, 5.5)),
    ("se", (5.0, 4.5)),
    ("sw", (3.0, 4.5)),
];

pub(crate) fn execute(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

pub(crate) fn drop_at(w: &mut Window, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = execute(w, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

pub(crate) fn resize_to(w: &mut Window, id: u32, width: f64, height: f64) {
    execute(w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": format!("{width} in")}));
    execute(w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Height", "formula": format!("{height} in")}));
}

pub(crate) fn protect(w: &mut Window, id: u32, locks: &[&str]) {
    if !locks.is_empty() {
        let on: serde_json::Map<String, Value> = locks.iter().map(|lock| ((*lock).to_owned(), Value::Bool(true))).collect();
        execute(w, "shape.protect", json!({"ids": [id], "locks": on}));
    }
}

pub(crate) fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

/// A window at 100% with Snap off, so that a drag lands where the pointer is.
pub(crate) fn window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    w
}

/// Presses at `from` and moves to `to` in steps, and stops there with the button still down.
pub(crate) fn press_and_move(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=6 {
        move_to(w, from + (to - from) * (step as f32 / 6.0));
    }
}

pub(crate) fn release(w: &mut Window, at: Pos2) {
    button(w, at, false);
    w.rest();
}

/// The boxes of the closed outlines the last frame painted with the pen of a drag's preview, one for each shape, on the screen.
pub(crate) fn ghosts(w: &Window) -> Vec<Rect> {
    fn walk(shape: &Shape, tokens: &Tokens, out: &mut Vec<Rect>) {
        match shape {
            Shape::Path(path)
                if path.closed && path.stroke.color == egui::epaint::ColorMode::Solid(tokens.edit_line) && (path.stroke.width - 1.5).abs() < 0.01 =>
            {
                out.push(Rect::from_points(&path.points));
            }
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, tokens, out)),
            _ => {}
        }
    }
    let tokens = Tokens::get(&w.ctx);
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &tokens, &mut out);
    }
    out
}

/// Where the box of a shape moved by `by` (page inches) is on the screen.
pub(crate) fn screen_box(w: &Window, id: u32, by: (f64, f64)) -> Rect {
    let (x, y, width, height) = frame_of(w, id);
    Rect::from_two_pos(at(w, x + by.0, y + by.1), at(w, x + width + by.0, y + height + by.1))
}

pub(crate) fn same(a: Rect, b: Rect) -> bool {
    (a.min - b.min).length() < 1.0 && (a.max - b.max).length() < 1.0
}

pub(crate) fn assert_ghost(what: &str, found: &[Rect], want: Rect) {
    assert!(found.iter().any(|g| same(*g, want)), "{what}: no ghost at {want:?}, painted {found:?}");
}

/// As a person drags: the ghost goes only along the axes the locks leave free, and not at all when both hold; the release puts the shape where the
/// ghost was.
#[test]
fn the_ghost_of_a_move_goes_only_where_the_release_puts_the_shape() {
    let drag = (1.5, 1.0);
    for (locks, went) in
        [(&[][..], drag), (&["move_x"][..], (0.0, drag.1)), (&["move_y"][..], (drag.0, 0.0)), (&["move_x", "move_y"][..], (0.0, 0.0))]
    {
        let mut w = window();
        let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
        protect(&mut w, id, locks);
        select(&mut w, &[id]);
        let was = frame_of(&w, id);
        let to = at(&w, 4.0 + drag.0, 5.0 + drag.1);
        let from = at(&w, 4.0, 5.0);
        press_and_move(&mut w, from, to);
        assert_ghost(&format!("{locks:?}"), &ghosts(&w), screen_box(&w, id, went));
        assert_eq!(ghosts(&w).len(), 1, "{locks:?}: one ghost");
        release(&mut w, to);
        let now = frame_of(&w, id);
        assert!((now.0 - was.0 - went.0).abs() < 1.0e-3 && (now.1 - was.1 - went.1).abs() < 1.0e-3, "{locks:?}: {was:?} to {now:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The same for a selection of several shapes: each by its own locks.
#[test]
fn the_ghosts_of_several_shapes_each_follow_their_own_locks() {
    let mut w = window();
    let free = drop_at(&mut w, "rectangle", (2.5, 5.0));
    let sideways = drop_at(&mut w, "rectangle", (5.0, 5.0));
    let held = drop_at(&mut w, "rectangle", (7.5, 5.0));
    protect(&mut w, sideways, &["move_y"]);
    protect(&mut w, held, &["move_x", "move_y"]);
    select(&mut w, &[free, sideways, held]);
    let (dx, dy) = (0.5, 1.5);
    let to = at(&w, 2.5 + dx, 5.0 + dy);
    let from = at(&w, 2.5, 5.0);
    press_and_move(&mut w, from, to);
    let found = ghosts(&w);
    assert_ghost("free", &found, screen_box(&w, free, (dx, dy)));
    assert_ghost("up and down locked", &found, screen_box(&w, sideways, (dx, 0.0)));
    assert_ghost("both locked", &found, screen_box(&w, held, (0.0, 0.0)));
    assert_eq!(found.len(), 3, "{found:?}");
    release(&mut w, to);
}

/// A copy-drag takes no lock (the copies are new shapes), so its ghost follows the pointer.
#[test]
fn the_ghost_of_a_copy_drag_follows_the_pointer_whatever_the_locks() {
    let mut w = window();
    let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
    protect(&mut w, id, &["move_x", "move_y"]);
    select(&mut w, &[id]);
    let (from, to) = (at(&w, 4.0, 5.0), at(&w, 5.5, 6.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    hold(&mut w, Modifiers::CTRL);
    button(&mut w, from, true);
    for step in 1..=6 {
        move_to(&mut w, from + (to - from) * (step as f32 / 6.0));
    }
    assert_ghost("copy", &ghosts(&w), screen_box(&w, id, (1.5, 1.0)));
    release(&mut w, to);
    hold(&mut w, Modifiers::NONE);
}

/// A rectangle 2 by 1 inches at (4, 5) with the `locks`, selected. → the window and the shape.
fn locked_box(locks: &[&str]) -> (Window, u32) {
    let mut w = window();
    let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
    resize_to(&mut w, id, 2.0, 1.0);
    protect(&mut w, id, locks);
    select(&mut w, &[id]);
    (w, id)
}

/// A side handle along a locked axis and, with both axes locked, every handle take no press and show no sizing cursor; a corner still sizes the free axis; with
/// `LockAspect` and one size lock the engine refuses every size, so no handle takes a press.
#[test]
fn a_handle_that_a_size_lock_holds_shows_no_sizing_cursor_and_a_press_there_moves_the_shape() {
    let all: Vec<&str> = HANDLES.iter().map(|(name, _)| *name).collect();
    for (locks, held) in [
        (&[][..], vec![]),
        (&["height"][..], vec!["n", "s"]),
        (&["width"][..], vec!["e", "w"]),
        (&["width", "height"][..], all.clone()),
        (&["aspect"][..], vec![]),
        (&["aspect", "height"][..], all.clone()),
    ] {
        for (name, place) in HANDLES {
            let what = format!("{locks:?}, handle {name}");
            let (mut w, id) = locked_box(locks);
            let here = at(&w, place.0, place.1);
            move_to(&mut w, here);
            let cursor = w.output().platform_output.cursor_icon;
            let holds = held.contains(&name);
            assert_eq!(RESIZES.contains(&cursor), !holds, "{what}: the cursor is {cursor:?}");
            let was = frame_of(&w, id);
            let to = at(&w, place.0 + 0.5, place.1 + 0.5);
            press_and_move(&mut w, here, to);
            let preview = w.state().drag_preview().unwrap_or_else(|| panic!("{what}: no drag"));
            assert_eq!(preview.sized.is_none(), holds, "{what}: a resize preview");
            assert_eq!(preview.delta.is_some(), holds, "{what}: the press reached the shape: a move");
            release(&mut w, to);
            if holds {
                let now = frame_of(&w, id);
                assert!((now.2 - was.2).abs() < 1.0e-9 && (now.3 - was.3).abs() < 1.0e-9, "{what}: sized {was:?} to {now:?}");
                assert!((now.0 - was.0 - 0.5).abs() < 1.0e-3 && (now.1 - was.1 - 0.5).abs() < 1.0e-3, "{what}: moved {was:?} to {now:?}");
            }
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}

/// A UML Member dropped on a metric page at 1:1 and shown at 53%, where it is 12.7 points tall: its top and bottom handles reach its middle. → the window and the Member.
pub(crate) fn small_member(locks: &[&str]) -> (Window, u32) {
    let mut w = window();
    run_command(&mut w, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    run_command(&mut w, "stencil.open", json!({"id": "uml-class"}));
    run_command(&mut w, "view.zoom", json!({"percent": 53}));
    let id = drop_at(&mut w, "uml-class.member", (5.0, 5.0));
    protect(&mut w, id, locks);
    select(&mut w, &[id]);
    (w, id)
}

pub(crate) fn middle_of(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

/// A press on the middle of a selected small Member that keeps its height moves it, and starts no resize preview.
#[test]
fn a_press_on_the_middle_of_a_small_member_locked_in_height_moves_it() {
    let (mut w, id) = small_member(&["height"]);
    assert!((frame_of(&w, id).3 - 6.35 / 25.4).abs() < 1.0e-6, "the Member is 6.35 mm tall: {:?}", frame_of(&w, id));
    let middle = middle_of(&w, id);
    let (from, to) = (at(&w, middle.0, middle.1), at(&w, middle.0, middle.1 - 1.0));
    let was = frame_of(&w, id);
    press_and_move(&mut w, from, to);
    let preview = w.state().drag_preview().expect("a drag");
    assert!(preview.sized.is_none(), "no resize preview: {preview:?}");
    assert!(preview.delta.is_some(), "a move: {preview:?}");
    release(&mut w, to);
    let now = frame_of(&w, id);
    assert!((now.3 - was.3).abs() < 1.0e-9, "its height: {was:?} to {now:?}");
    assert!((was.1 - now.1 - 1.0).abs() < 1.0e-2, "moved down: {was:?} to {now:?}");
}

/// No spec row says which wins where a small shape's handles overlap its middle, so the order stands: the sizing handle takes the press (`gesture.rs`, the Pointer Tool's press).
#[test]
fn a_small_shape_with_no_lock_keeps_the_order_the_sizing_handle_wins_over_its_middle() {
    let (mut w, id) = small_member(&[]);
    execute(&mut w, "shape.protect", json!({"ids": [id], "locks": {"height": false}}));
    let middle = middle_of(&w, id);
    let (from, to) = (at(&w, middle.0, middle.1), at(&w, middle.0, middle.1 + 0.5));
    press_and_move(&mut w, from, to);
    let preview = w.state().drag_preview().expect("a drag");
    assert!(preview.sized.is_some() && preview.delta.is_none(), "the top handle: {preview:?}");
    release(&mut w, to);
}

/// Pictures of the drags above, written to the folder `LOCK_GHOST_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the drags to LOCK_GHOST_DUMP, for a person to look at"]
fn a_look_at_the_ghosts_of_a_move_and_the_handles_of_a_locked_shape() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LOCK_GHOST_DUMP").expect("LOCK_GHOST_DUMP names the folder to write to"));
    let look = || {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "snap.set", json!({"snap": false}));
        (w, textures)
    };
    let shot = |w: &Window, textures: &Textures, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, textures));

    // One shape locked left and right: its ghost goes up only. Both ways: it stays.
    for (name, locks) in [("1-locked-left-and-right", &["move_x"][..]), ("2-locked-both-ways", &["move_x", "move_y"][..])] {
        let (mut w, textures) = look();
        let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
        protect(&mut w, id, locks);
        select(&mut w, &[id]);
        let (from, to) = (at(&w, 4.0, 5.0), at(&w, 7.0, 6.5));
        press_and_move(&mut w, from, to);
        shot(&w, &textures, name);
    }
    // Three together: free, locked up and down, locked both ways.
    let (mut w, textures) = look();
    let free = drop_at(&mut w, "rectangle", (2.5, 4.0));
    let sideways = drop_at(&mut w, "rectangle", (5.0, 4.0));
    let held = drop_at(&mut w, "rectangle", (7.5, 4.0));
    protect(&mut w, sideways, &["move_y"]);
    protect(&mut w, held, &["move_x", "move_y"]);
    select(&mut w, &[free, sideways, held]);
    let (from, to) = (at(&w, 2.5, 4.0), at(&w, 3.0, 6.0));
    press_and_move(&mut w, from, to);
    shot(&w, &textures, "3-three-shapes");
    // The small Member that keeps its height, selected, then dragged by its middle: a move and no resize preview.
    let (mut w, textures) = look();
    run_command(&mut w, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    run_command(&mut w, "stencil.open", json!({"id": "uml-class"}));
    run_command(&mut w, "view.zoom", json!({"percent": 53}));
    let id = drop_at(&mut w, "uml-class.member", (5.0, 5.0));
    protect(&mut w, id, &["height"]);
    select(&mut w, &[id]);
    shot(&w, &textures, "4-small-member-selected");
    let middle = middle_of(&w, id);
    let (from, to) = (at(&w, middle.0, middle.1), at(&w, middle.0 + 0.5, middle.1 - 1.5));
    press_and_move(&mut w, from, to);
    shot(&w, &textures, "5-small-member-dragged");
}
