//! A dialog that is up while another drawing takes the place of the one it was opened on: a file chooser is not modal, so the person can open a dialog under it and then choose the
//! file, and a program can run `file.new` or `file.open` at any time. What the dialog holds is about pages and shapes that are gone.

use serde_json::json;

use crate::edit::text::editing::{drag_tile_to, edit_window, key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, press, run_command};

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Presses the control `name` if the last frame drew it.
fn press_if_drawn(w: &mut Window, name: &str) {
    if w.state().element(name).is_some() {
        press(w, name);
        w.rest();
    }
}

/// Puts a new drawing in the place of the window's, as a program does, with one shape made from `master`, which has the `ID` 1 as the old drawing's shape had. Gives its undo steps.
fn replace_the_drawing(w: &mut Window, master: &str) -> usize {
    run_command(w, "file.new", json!({}));
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": 5.5, "y": 4.5})).unwrap();
    assert_eq!(dropped["id"], 1, "the shape of the new drawing has the ID of the old one's");
    w.rest();
    undo_steps(w)
}

/// Protection keeps the shapes and the page it was opened on, Ruler & Grid its page, and the Schedule dialogs their page and shape: OK pressed after another drawing took the place of the
/// one they were opened on writes nothing to it.
#[test]
fn a_dialog_about_a_page_or_a_shape_writes_nothing_to_the_drawing_that_replaced_its_own() {
    let mut written = Vec::new();
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.box.width");
    let steps = replace_the_drawing(&mut w, "rectangle");
    press_if_drawn(&mut w, "protection.ok");
    if undo_steps(&w) != steps {
        written.push("a lock of the shape");
    }

    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.rulerGrid", json!({}));
    press(&mut w, "rulergrid.grid_origin.x");
    key(&mut w, egui::Key::A, ctrl());
    type_text(&mut w, "1.5");
    let steps = replace_the_drawing(&mut w, "rectangle");
    press_if_drawn(&mut w, "rulergrid.ok");
    if undo_steps(&w) != steps {
        written.push("a grid origin of the page");
    }

    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("stencil.open", &json!({"id": "calendar"})).unwrap();
    assert!(w.state_mut().show_stencil("calendar"));
    w.rest();
    drag_tile_to(&mut w, "Month", 5.5, 4.5);
    assert!(!w.state().window_state()["scheduleDialog"].is_null(), "the drop opens the Calendar dialog");
    let steps = replace_the_drawing(&mut w, "calendar.month");
    press_if_drawn(&mut w, "schedule.ok");
    if undo_steps(&w) != steps {
        written.push("the month of a calendar");
    }
    assert!(written.is_empty(), "OK wrote to the drawing that replaced the dialog's own: {written:?}");
}
