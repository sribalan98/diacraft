//! The mark of the Tabs tab's list of stops: Remove and Modify are about the stop that is marked.

use diacraft_doc::{CellAddr, Lookup, Owner, RowKey};
use serde_json::json;

use crate::edit::text::editing::{drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, press, run_command};

fn type_in(w: &mut Window, name: &str, text: &str) {
    press(w, name);
    w.rest();
    key(w, egui::Key::A, ctrl());
    type_text(w, text);
}

/// The stop at 3 is marked, and a stop at 1 is added before it: the mark stays on the stop at 3, and Remove takes that one out.
#[test]
fn a_stop_added_before_the_marked_one_leaves_the_mark_on_its_stop() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "window.textDialog", json!({"tab": "Tabs"}));
    for place in ["2", "3"] {
        type_in(&mut w, "textdialog.tabs.position", place);
        press(&mut w, "textdialog.tabs.add");
    }
    press(&mut w, "textdialog.tabs.stop.1");
    type_in(&mut w, "textdialog.tabs.position", "1");
    press(&mut w, "textdialog.tabs.add");
    press(&mut w, "textdialog.tabs.remove");
    press(&mut w, "textdialog.ok");
    w.rest();
    let doc = w.state().session().document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    let place = |name: &str| match shape.sheet.lookup(&CellAddr::in_row("Tabs", None, RowKey::Ix(0), name)) {
        Lookup::Found(c) => c.value.as_ref().map(|v| v.text().to_owned()),
        _ => None,
    };
    let stops = ["Position0", "Position1", "Position2"].map(place);
    assert_eq!(stops, [Some("1".to_owned()), Some("2".to_owned()), None], "Remove took out a stop that was not marked");
}
