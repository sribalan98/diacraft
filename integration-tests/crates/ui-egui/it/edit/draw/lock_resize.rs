//! What a resize drag shows is what the release does with the size locks.
//! One shape's handles keep a locked axis where it is and size a shape locked in proportion by one factor; the handles of the box
//! round several shapes show each shape as `shape.resize` with `ids` leaves it. The pointer is given to egui as a person's would be; what is checked is the preview (the drag's
//! `sized`, the outlines the last frame painted) against the drawing the release leaves.

use egui::{Pos2, Rect};
use serde_json::json;

use crate::edit::draw::lock_ghost::{
    assert_ghost, drop_at, execute, ghosts, press_and_move, protect, release, resize_to, screen_box, select, window,
};
use crate::edit::select_look::selection_look::handles;
use crate::edit::text::editing::{at, frame_of};
use crate::support::{Window, move_to};

const TOL: f64 = 1.0e-6;

/// The eight handles of a box 2 by 1 inches with its middle at (4, 5): their name, their place, and the lock that bars them.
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

/// What a drag of a handle showed and what it left.
struct Drag {
    /// The box the preview said the shape comes to (the drag's `sized`).
    shown: (f64, f64, f64, f64),
    /// The outlines the last frame painted with the pen of a drag's preview.
    outlines: Vec<Rect>,
    /// The box the shape has after the release.
    now: (f64, f64, f64, f64),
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

fn near(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    (a.0 - b.0).abs() < TOL && (a.1 - b.1).abs() < TOL && (a.2 - b.2).abs() < TOL && (a.3 - b.3).abs() < TOL
}

/// Drags the handle at the page place `from` by `by`, holds, and reads the preview. Then lets go.
fn drag_and_read(w: &mut Window, id: u32, from: (f64, f64), by: (f64, f64)) -> Drag {
    let (a, b) = (at(w, from.0, from.1), at(w, from.0 + by.0, from.1 + by.1));
    press_and_move(w, a, b);
    let shown = w.state().drag_preview().and_then(|d| d.sized).unwrap_or_else(|| panic!("no resize preview for shape {id}"));
    let outlines = ghosts(w);
    release(w, b);
    Drag { shown, outlines, now: frame_of(w, id) }
}

/// One lock, a corner: the corner drag keeps the proportions of the box, the release keeps the locked axis, and the preview shows the release (2 by 1 dragged by a
/// corner comes to a wider box, 1 high).
#[test]
fn a_corner_drag_of_a_shape_locked_in_height_previews_the_width_alone() {
    let (mut w, id) = locked_box(&["height"]);
    let was = frame_of(&w, id);
    let Drag { shown, outlines, now } = drag_and_read(&mut w, id, (5.0, 5.5), (1.0, 0.7));
    assert!(near(shown, now), "the preview {shown:?} is the release {now:?}");
    assert!((now.3 - was.3).abs() < TOL && now.2 > was.2 + 0.5, "the height is kept and the width grew: {was:?} to {now:?}");
    assert!(
        outlines.iter().any(|g| (g.height() - screen_box(&w, id, (0.0, 0.0)).height()).abs() < 1.0),
        "the painted outline is as tall as the shape: {outlines:?}"
    );
    assert_eq!(w.state().ui_panics(), 0);
}

/// The same with `LockWidth`: the height changes and the width stays.
#[test]
fn a_corner_drag_of_a_shape_locked_in_width_previews_the_height_alone() {
    let (mut w, id) = locked_box(&["width"]);
    let was = frame_of(&w, id);
    let Drag { shown, now, .. } = drag_and_read(&mut w, id, (5.0, 5.5), (1.0, 0.7));
    assert!(near(shown, now), "the preview {shown:?} is the release {now:?}");
    assert!((now.2 - was.2).abs() < TOL && now.3 > was.3 + 0.3, "the width is kept and the height grew: {was:?} to {now:?}");
}

/// A side of a shape locked in proportion dragged 1 inch out comes to 3 by 1.5, the side pulled moving and the other axis growing about its middle.
#[test]
fn a_side_drag_of_a_shape_locked_in_proportion_previews_both_axes() {
    let (mut w, id) = locked_box(&["aspect"]);
    let Drag { shown, outlines, now } = drag_and_read(&mut w, id, (5.0, 5.0), (1.0, 0.0));
    assert!(near(now, (3.0, 4.25, 3.0, 1.5)), "the release: {now:?}");
    assert!(near(shown, now), "the preview {shown:?} is the release {now:?}");
    assert_ghost("outline", &outlines, screen_box(&w, id, (0.0, 0.0)));
}

/// Every handle that takes a press, under each lock: the preview is the box the release leaves, and the outline painted is the shape's box after it.
#[test]
fn the_preview_of_every_handle_is_what_the_release_leaves() {
    for (locks, barred) in [(&[][..], &[][..]), (&["height"][..], &["n", "s"][..]), (&["width"][..], &["e", "w"][..]), (&["aspect"][..], &[][..])] {
        for (name, place) in HANDLES.into_iter().filter(|(name, _)| !barred.contains(name)) {
            let what = format!("{locks:?}, handle {name}");
            let (mut w, id) = locked_box(locks);
            let Drag { shown, outlines, now } = drag_and_read(&mut w, id, place, (0.5, 0.3));
            assert!(near(shown, now), "{what}: the preview {shown:?} is the release {now:?}");
            assert!(
                outlines.iter().any(|g| (g.min - screen_box(&w, id, (0.0, 0.0)).min).length() < 1.5),
                "{what}: outline {outlines:?} against {now:?}"
            );
        }
    }
}

/// The drag's `sized` reaches `ui.inspect` as what the release leaves, and the status bar shows the size the release gives.
#[test]
fn the_status_bar_gives_the_size_the_release_keeps() {
    let (mut w, id) = locked_box(&["height"]);
    let (a, b) = (at(&w, 5.0, 5.5), at(&w, 6.0, 6.2));
    press_and_move(&mut w, a, b);
    let words = w.state().selection_summary().expect("the status bar names the size");
    assert!(words.contains("Height: 1 in"), "{words}");
    release(&mut w, b);
    assert!((frame_of(&w, id).3 - 1.0).abs() < TOL);
}

/// Locks that keep the size whole bar every handle, so they reach a release only when they are set while the button is down. The release then sends the box the handle
/// made, not the box the locks keep, and the status bar says why the shape stays.
#[test]
fn a_shape_locked_whole_during_a_corner_drag_says_why_on_release() {
    let (mut w, id) = locked_box(&[]);
    let before = frame_of(&w, id);
    let (a, b, c) = (at(&w, 5.0, 5.5), at(&w, 6.0, 6.2), at(&w, 6.1, 6.2));
    press_and_move(&mut w, a, b);
    // Not `protect`: that rests the window, which goes on repainting while the button is down.
    w.state_mut().execute("shape.protect", &json!({"ids": [id], "locks": {"width": true, "height": true}})).unwrap();
    move_to(&mut w, c);
    release(&mut w, c);
    assert!(near(frame_of(&w, id), before), "{:?}", frame_of(&w, id));
    let words = w.state().notice().unwrap_or_default();
    assert!(words.contains("is locked against sizing"), "{words}");
}

// ---- the handles of the box round several shapes -------------------------------------------------------------------------------------------------------------

/// Four rectangles 1.5 by 1 inches in a row at y 5: free, locked in height, locked in proportion, and locked in width and height (left alone by a stretch).
fn four_in_a_row() -> (Window, [u32; 4]) {
    let mut w = window();
    let ids = [2.0, 4.0, 6.0, 8.0].map(|x| {
        let id = drop_at(&mut w, "rectangle", (x, 5.0));
        resize_to(&mut w, id, 1.5, 1.0);
        id
    });
    protect(&mut w, ids[1], &["height"]);
    protect(&mut w, ids[2], &["aspect"]);
    protect(&mut w, ids[3], &["width", "height"]);
    select(&mut w, &ids);
    (w, ids)
}

/// The handle of the combined box furthest to the upper right (a corner), or the one on the middle of the right side.
fn combined_handle(w: &Window, corner: bool) -> Pos2 {
    let all: Vec<Pos2> = handles(w).into_iter().map(|(c, _)| c).collect();
    if corner {
        return all.into_iter().max_by(|a, b| (a.x - a.y).total_cmp(&(b.x - b.y))).expect("a handle");
    }
    let right = all.iter().map(|c| c.x).fold(f32::NEG_INFINITY, f32::max);
    let mut side: Vec<Pos2> = all.into_iter().filter(|c| (c.x - right).abs() < 1.0).collect();
    side.sort_by(|a, b| a.y.total_cmp(&b.y));
    side[side.len() / 2]
}

/// While the combined box is dragged, each shape is drawn as the release leaves it: the free one stretched, the one locked in height wider and as tall as it was, the
/// one locked in proportion by one factor, and the one locked both ways where it was.
#[test]
fn the_handles_of_the_box_round_several_shapes_preview_each_shapes_locks() {
    for (corner, by) in [(true, egui::vec2(60.0, -40.0)), (false, egui::vec2(120.0, 0.0))] {
        let (mut w, ids) = four_in_a_row();
        let was: Vec<Rect> = ids.iter().map(|id| screen_box(&w, *id, (0.0, 0.0))).collect();
        let from = combined_handle(&w, corner);
        press_and_move(&mut w, from, from + by);
        let shown = ghosts(&w);
        release(&mut w, from + by);
        for (id, before) in ids.iter().zip(&was) {
            let after = screen_box(&w, *id, (0.0, 0.0));
            assert!(
                shown.iter().any(|g| (g.min - after.min).length() < 1.0 && (g.max - after.max).length() < 1.0),
                "corner {corner}: shape {id} {before:?} is drawn at {after:?}: {shown:?}"
            );
        }
        let (height, alone) = (frame_of(&w, ids[1]).3, frame_of(&w, ids[3]));
        assert!((height - 1.0).abs() < TOL, "the shape locked in height keeps it: {height}");
        assert!(
            (alone.2 - 1.5).abs() < TOL && (alone.3 - 1.0).abs() < TOL && (alone.0 - 7.25).abs() < TOL,
            "the shape locked both ways is left alone: {alone:?}"
        );
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// When every shape of the set is left alone by its locks the stretch does nothing, so the handles take no press: a press there is what is under it (empty paper: a net).
#[test]
fn the_handles_of_a_box_of_shapes_all_left_alone_take_no_press() {
    let mut w = window();
    let ids = [3.0, 6.0].map(|x| {
        let id = drop_at(&mut w, "rectangle", (x, 5.0));
        resize_to(&mut w, id, 1.5, 1.0);
        protect(&mut w, id, &["width", "height"]);
        id
    });
    select(&mut w, &ids);
    let from = combined_handle(&w, true);
    move_to(&mut w, from);
    assert!(
        !matches!(w.output().platform_output.cursor_icon, egui::CursorIcon::ResizeNeSw | egui::CursorIcon::ResizeNwSe),
        "no sizing arrow over a handle that does nothing"
    );
    let steps = w.state().session().history().map_or(0, |h| h.undo_len());
    press_and_move(&mut w, from, from + egui::vec2(60.0, -40.0));
    assert!(w.state().drag_preview().is_none_or(|d| d.sized.is_none()), "no resize preview");
    release(&mut w, from + egui::vec2(60.0, -40.0));
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps, "nothing was sent");
    assert_eq!(execute(&mut w, "shape.protection", json!({"ids": [ids[0]]}))["shapes"][0]["id"], ids[0]);
}

/// A resize of a set passes over a line with a locked end, so the handles of a box of such lines take no press.
#[test]
fn the_handles_of_a_box_of_lines_with_locked_ends_take_no_press() {
    let mut w = window();
    let ids = [3.0, 6.0].map(|x| {
        let drawn = execute(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[x, 5.0], [x + 1.5, 6.0]]}));
        let id = u32::try_from(drawn["id"].as_u64().unwrap()).unwrap();
        protect(&mut w, id, &["begin"]);
        id
    });
    select(&mut w, &ids);
    // The upper left corner: no line passes there.
    let from = handles(&w).into_iter().map(|(c, _)| c).min_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y))).expect("a handle");
    let steps = w.state().session().history().map_or(0, |h| h.undo_len());
    press_and_move(&mut w, from, from + egui::vec2(-60.0, -40.0));
    assert!(w.state().drag_preview().is_none_or(|d| d.sized.is_none()), "no resize preview");
    release(&mut w, from + egui::vec2(-60.0, -40.0));
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps, "nothing was sent");
}

// ---- DragPreview.locked ---------------------------------------------------------------------------------------------------------------------------------------

/// `drag.locked` of the preview names each shape a move lock holds and the distance it goes, where `delta` stays the distance the release sends.
#[test]
fn the_drag_preview_names_the_shapes_the_move_locks_hold_and_how_far_they_go() {
    let mut w = window();
    let free = drop_at(&mut w, "rectangle", (2.5, 5.0));
    let sideways = drop_at(&mut w, "rectangle", (5.0, 5.0));
    let held = drop_at(&mut w, "rectangle", (7.5, 5.0));
    protect(&mut w, sideways, &["move_y"]);
    protect(&mut w, held, &["move_x", "move_y"]);
    select(&mut w, &[free, sideways, held]);
    let (a, b) = (at(&w, 2.5, 5.0), at(&w, 3.0, 6.5));
    press_and_move(&mut w, a, b);
    let preview = w.state().drag_preview().expect("a drag");
    let delta = preview.delta.expect("a move");
    assert!((delta.0 - 0.5).abs() < 1.0e-3 && (delta.1 - 1.5).abs() < 1.0e-3, "the release sends the pointer's distance: {delta:?}");
    let mut locked = preview.locked.clone();
    locked.sort_by_key(|(id, _)| *id);
    let want = [(sideways, (delta.0, 0.0)), (held, (0.0, 0.0))];
    assert_eq!(locked.iter().map(|(id, _)| *id).collect::<Vec<_>>(), want.iter().map(|(id, _)| *id).collect::<Vec<_>>(), "{locked:?}");
    for ((_, got), (_, want)) in locked.iter().zip(want) {
        assert!((got.0 - want.0).abs() < 1.0e-9 && (got.1 - want.1).abs() < 1.0e-9, "{locked:?}");
    }
    let json = w.state().window_state();
    assert_eq!(json["drag"]["locked"].as_array().map(Vec::len), Some(2), "{}", json["drag"]);
    release(&mut w, b);
}

/// Pictures of the drags above while they are held, written to the folder `LOCK_RESIZE_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the drags to LOCK_RESIZE_DUMP, for a person to look at"]
fn a_look_at_the_resize_previews() {
    use diacraft_ui_egui::DiacraftApp;
    use diacraft_ui_egui::render_worker::bundled_drawer;

    use crate::stencils::stencils::{Textures, paint, save_png};
    use crate::support::{Rest, fast_window_with};
    let dir = std::path::PathBuf::from(std::env::var_os("LOCK_RESIZE_DUMP").expect("LOCK_RESIZE_DUMP names the folder to write to"));
    let look = || {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.rest();
        crate::support::run_command(&mut w, "view.zoom", json!({"percent": 100}));
        crate::support::run_command(&mut w, "snap.set", json!({"snap": false}));
        (w, textures)
    };
    let shot = |w: &Window, textures: &Textures, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, textures));
    let boxed = |w: &mut Window, locks: &[&str]| {
        let id = drop_at(w, "rectangle", (4.0, 5.0));
        resize_to(w, id, 2.0, 1.0);
        protect(w, id, locks);
        select(w, &[id]);
        id
    };
    // A corner of a shape locked in height: wider, as tall as it was.
    let (mut w, textures) = look();
    boxed(&mut w, &["height"]);
    let (a, b) = (at(&w, 5.0, 5.5), at(&w, 6.2, 6.3));
    press_and_move(&mut w, a, b);
    shot(&w, &textures, "1-corner-of-a-shape-locked-in-height");
    // A side of a shape locked in proportion: both axes grow.
    let (mut w, textures) = look();
    boxed(&mut w, &["aspect"]);
    let (a, b) = (at(&w, 5.0, 5.0), at(&w, 6.0, 5.0));
    press_and_move(&mut w, a, b);
    shot(&w, &textures, "2-side-of-a-shape-locked-in-proportion");
    // The box round four shapes (free, height, proportion, width and height): its corner, and its side.
    for (name, corner, by) in [("3-four-shapes-corner", true, egui::vec2(60.0, -40.0)), ("4-four-shapes-side", false, egui::vec2(120.0, 0.0))] {
        let (mut w, textures) = look();
        let ids = [2.0, 4.0, 6.0, 8.0].map(|x| {
            let id = drop_at(&mut w, "rectangle", (x, 5.0));
            resize_to(&mut w, id, 1.5, 1.0);
            id
        });
        protect(&mut w, ids[1], &["height"]);
        protect(&mut w, ids[2], &["aspect"]);
        protect(&mut w, ids[3], &["width", "height"]);
        select(&mut w, &ids);
        let from = combined_handle(&w, corner);
        press_and_move(&mut w, from, from + by);
        shot(&w, &textures, name);
    }
}
