//! Arrow keys that arrive faster than the window draws, several in one frame, as a program that sends keys gives them or a slow frame collects them: each press
//! is one move and one undo step.

use egui::{Event, Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{edit_window, frame_of, key, shape_ids};
use crate::support::{Rest, Window, run_command};

/// A window on a new drawing with one selected rectangle, Snap on; → the window and the shape's id.
fn rectangle() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3.5, 4.0], [4.5, 4.6]]}));
    let id = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    (w, id)
}

/// The presses and releases of `keys`, with `modifiers` held, all in one frame.
fn all_at_once(w: &mut Window, keys: &[Key], modifiers: Modifiers) {
    for &key in keys {
        for pressed in [true, false] {
            w.input_mut().events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
        }
    }
    w.step();
    w.rest();
}

#[test]
fn every_press_in_one_frame_moves_the_selection_as_presses_one_by_one_do() {
    use Key::{ArrowDown, ArrowRight, ArrowUp};
    for (keys, modifiers) in [
        (vec![ArrowRight, ArrowRight, ArrowRight, ArrowDown, ArrowDown, ArrowDown], Modifiers::NONE),
        // The order of the presses is kept: up, right, up is not right, up, up.
        (vec![ArrowUp, ArrowRight, ArrowUp], Modifiers::NONE),
        (vec![ArrowRight, ArrowRight, ArrowUp], Modifiers::SHIFT),
    ] {
        let (mut slow, a) = rectangle();
        for &k in &keys {
            key(&mut slow, k, modifiers);
        }
        let (mut fast, b) = rectangle();
        let start = frame_of(&fast, b);
        all_at_once(&mut fast, &keys, modifiers);
        assert_eq!(frame_of(&fast, b), frame_of(&slow, a), "{keys:?} {modifiers:?}");
        // Each press is its own undo step.
        for _ in &keys {
            run_command(&mut fast, "edit.undo", json!({}));
        }
        assert_eq!(frame_of(&fast, b), start, "{keys:?}: one undo for each press");
    }
}
