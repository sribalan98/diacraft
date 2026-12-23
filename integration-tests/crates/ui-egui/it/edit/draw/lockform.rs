//! **The answer form in the window** (an error only if nothing changed): a command a lock refuses whole shows the error's words
//! in the status bar (or, for a dialog that is open already, in its own line), keeps the selection, opens no dialog and makes no undo step. The window holds no rule of its own:
//! it shows the engine's error.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value, WriteOrigin};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{drag_with, key};
use crate::support::{Rest, Window, fast_window, press, run_command};

/// The words every refusal by a Protection lock ends with.
const TAIL: &str = "a lock is cleared in the Protection dialog or the ShapeSheet";

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or("").to_owned()
}

/// A window at 100% on a rectangle at (4, 5) holding 1 in each of the lock cells `cells`, made as a file holds them, and selected.
fn locked_window(cells: &[&str]) -> (Window, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let cells: Vec<String> = cells.iter().map(|c| (*c).to_owned()).collect();
    s.edit("test: the lock cells", move |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        for cell in &cells {
            d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(Value::from_text("1")), WriteOrigin::Drawing).unwrap();
        }
        Ok(())
    })
    .unwrap();
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    w.rest();
    (w, id)
}

/// What the status bar must say of a refusal, and what must stay.
fn refused_and_kept(w: &Window, id: u32, before: usize, words: &str) {
    let said = notice(w);
    assert!(said.contains(words) && said.contains(TAIL), "the status bar: {said:?}");
    assert_eq!(w.state().selection(), [id], "the shape stays selected");
    assert_eq!(steps(w), before, "no undo step");
    assert!(!w.state().is_modal_open(), "no dialog opens");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_arrow_key_on_a_shape_locked_both_ways_says_the_refusal_and_keeps_the_shape_selected() {
    let (mut w, id) = locked_window(&["LockMoveX", "LockMoveY"]);
    let before = steps(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    refused_and_kept(&w, id, before, "is locked against moving");
    key(&mut w, Key::ArrowUp, Modifiers::SHIFT);
    refused_and_kept(&w, id, before, "is locked against moving");
}

#[test]
fn a_drag_of_a_shape_locked_both_ways_says_the_refusal() {
    let (mut w, id) = locked_window(&["LockMoveX", "LockMoveY"]);
    let before = steps(&w);
    drag_with(&mut w, (4.0, 5.0), (5.5, 3.5), Modifiers::NONE);
    refused_and_kept(&w, id, before, "is locked against moving");
}

#[test]
fn the_delete_key_on_a_shape_locked_against_deletion_says_the_refusal() {
    let (mut w, id) = locked_window(&["LockDelete"]);
    let before = steps(&w);
    key(&mut w, Key::Delete, Modifiers::NONE);
    refused_and_kept(&w, id, before, "is locked against deletion, so it was not deleted");
    // A Cut still copies: it says the note and is no error.
    run_command(&mut w, "clipboard.cut", json!({}));
    let said = notice(&w);
    assert!(said.contains("so it was not removed") && !said.contains(TAIL) && !said.contains("failed"), "the status bar: {said:?}");
}

#[test]
fn align_of_a_locked_shape_says_the_refusal() {
    let (mut w, id) = locked_window(&["LockMoveX", "LockMoveY"]);
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 7.0})).unwrap();
    let free = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [free, id]}));
    w.rest();
    let before = steps(&w);
    let refusal = w.state_mut().execute("arrange.align", &json!({"how": "left"})).unwrap_err().to_string();
    assert!(refusal.contains("is locked against moving") && refusal.contains(TAIL), "{refusal}");
    press(&mut w, "ribbon.Home.AlignGallery");
    w.rest();
    press(&mut w, "menu.AlignShapesLeft");
    w.rest();
    let said = notice(&w);
    assert!(said.contains("is locked against moving") && said.contains(TAIL), "the status bar: {said:?}");
    assert_eq!(w.state().selection(), [free, id]);
    assert_eq!(steps(&w), before);
}

#[test]
fn replace_all_whose_every_match_is_on_a_locked_layer_says_so_in_the_dialog() {
    let (mut w, id) = locked_window(&[]);
    w.state_mut().execute("shape.set_text", &json!({"id": id, "page": 1, "text": "alpha"})).unwrap();
    for (command, params) in [
        ("layer.add", json!({"page": 1, "name": "Frozen"})),
        ("layer.assign", json!({"page": 1, "ids": [id], "layers": ["Frozen"]})),
        ("layer.set", json!({"page": 1, "layer": "Frozen", "lock": true})),
    ] {
        w.state_mut().execute(command, &params).unwrap();
    }
    run_command(&mut w, "window.find", json!({"mode": "replace", "what": "alpha", "with": "omega"}));
    w.rest();
    let before = steps(&w);
    press(&mut w, "find.replace_all");
    w.rest();
    let line = w.state().window_state()["find"]["line"].as_str().unwrap_or_default().to_owned();
    assert!(line.contains("on a locked layer") && line.contains("nothing was replaced"), "the dialog's line: {line:?}");
    assert_eq!(steps(&w), before);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn re_layout_of_shapes_that_are_all_on_a_locked_layer_says_so() {
    let (mut w, id) = locked_window(&[]);
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 5.0})).unwrap();
    let other = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let joined = w.state_mut().execute("connector.add", &json!({"from": {"id": id}, "to": {"id": other}})).unwrap();
    let line = u32::try_from(joined["id"].as_u64().unwrap()).unwrap();
    // The first layout writes the page's layout cells: after it nothing is left for a second to change.
    run_command(&mut w, "window.relayout", json!({}));
    for (command, params) in [
        ("layer.add", json!({"page": 1, "name": "Frozen"})),
        ("layer.assign", json!({"page": 1, "ids": [id, other, line], "layers": ["Frozen"]})),
        ("layer.set", json!({"page": 1, "layer": "Frozen", "lock": true})),
    ] {
        w.state_mut().execute(command, &params).unwrap();
    }
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let before = steps(&w);
    let refusal = w.state_mut().execute("window.relayout", &json!({})).unwrap_err().to_string();
    assert!(refusal.contains("on a locked layer") && refusal.contains("nothing was laid out"), "{refusal}");
    assert_eq!(steps(&w), before);
}
