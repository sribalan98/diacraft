//! The boxes of the Text dialog that show nothing because the shapes selected differ.

use serde_json::json;

use crate::edit::text::editing::{edit_window, key, shape_ids, type_text};
use crate::support::{Rest, press, run_command};

/// The text of the two shapes is 80 and 150 per cent wide, so the Scale box shows nothing. A number typed in it and taken out again leaves the box as it was shown: OK writes nothing and closes.
#[test]
fn a_box_that_showed_nothing_and_is_emptied_again_is_as_it_was() {
    let mut w = edit_window([1280.0, 900.0]);
    for (x, scale) in [(3.0, 80), (7.0, 150)] {
        let id = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap()["id"].clone();
        run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
        run_command(&mut w, "text.format", json!({"ids": [id], "scale": scale}));
    }
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    let steps = w.state().session().history().unwrap().undo_len();
    run_command(&mut w, "window.textDialog", json!({"tab": "Character"}));
    press(&mut w, "textdialog.scale");
    w.rest();
    key(&mut w, egui::Key::A, crate::files::saving::ctrl());
    type_text(&mut w, "5");
    key(&mut w, egui::Key::Backspace, egui::Modifiers::NONE);
    press(&mut w, "textdialog.ok");
    w.rest();
    assert!(w.state().element("textdialog.ok").is_none(), "OK refused a box that holds what it showed");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps);
}

/// The spacing of the two shapes differs, so By shows nothing: Expanded with no number typed cannot mean a number of its own, and OK asks for one and writes nothing.
#[test]
fn expanded_over_spacing_that_differs_asks_for_a_number() {
    let mut w = edit_window([1280.0, 900.0]);
    for (x, spacing) in [(3.0, 1), (7.0, 3)] {
        let id = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap()["id"].clone();
        run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
        run_command(&mut w, "text.format", json!({"ids": [id], "spacing": spacing}));
    }
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    let steps = w.state().session().history().unwrap().undo_len();
    run_command(&mut w, "window.textDialog", json!({"tab": "Character"}));
    press(&mut w, "textdialog.spacing.expanded");
    w.rest();
    press(&mut w, "textdialog.ok");
    w.rest();
    assert!(w.state().element("textdialog.ok").is_some(), "OK sent a spacing that nobody typed");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps);
}
