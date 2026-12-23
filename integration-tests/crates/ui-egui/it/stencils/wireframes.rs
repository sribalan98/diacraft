//! The wireframe stencils in the window: a person's drop of a master configured on drop opens the Shape Data card for the rows its
//! spec names (Date Picker: Month, Year, Begin week on, Date), a program's drop opens nothing, and the Hyperlink control opens the hyperlink editor. The pointer is given to egui as a
//! person's would be.

use serde_json::{Value as Json, json};

use crate::edit::text::editing::{drag_tile_to, edit_window, shape_ids};
use crate::support::Window;

/// A window that shows the stencil `stencil`.
fn window_showing(stencil: &str) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("stencil.open", &json!({"id": stencil})).unwrap();
    assert!(w.state_mut().show_stencil(stencil));
    crate::support::Rest::rest(&mut w);
    w
}

/// Drags the tile `name` onto the page and gives the new shape's `ID`.
fn drop_tile(w: &mut Window, name: &str, x: f64, y: f64) -> u32 {
    let before = shape_ids(w);
    drag_tile_to(w, name, x, y);
    let after = shape_ids(w);
    *after.iter().find(|id| !before.contains(id)).unwrap_or_else(|| panic!("the tile {name} dropped nothing"))
}

fn ask(w: &Window) -> Json {
    w.state().window_state()["shapeData"]["ask"].clone()
}

#[test]
fn a_hand_drop_of_the_date_picker_opens_the_shape_data_card_for_its_four_rows() {
    let mut w = window_showing("wireframe-web-controls");
    let id = drop_tile(&mut w, "Date Picker", 4.0, 5.0);
    let card = ask(&w);
    assert_eq!(card["id"], json!(id), "{card}");
    let labels: Vec<&str> = card["fields"].as_array().unwrap().iter().filter_map(|f| f["label"].as_str()).collect();
    assert_eq!(labels, ["Month", "Year", "Begin week on", "Date"]);
}

#[test]
fn a_programs_drop_of_the_date_picker_opens_nothing() {
    let mut w = window_showing("wireframe-web-controls");
    w.state_mut().execute("shape.drop", &json!({"master": "wireframe-web-controls.date-picker", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    crate::support::Rest::rest(&mut w);
    assert!(ask(&w).is_null(), "{}", ask(&w));
}

#[test]
fn a_hand_drop_of_the_hyperlink_control_opens_the_hyperlink_editor() {
    let mut w = window_showing("ui-controls");
    let id = drop_tile(&mut w, "Hyperlink", 4.0, 5.0);
    let links = w.state().window_state()["hyperlinks"].clone();
    assert!(!links.is_null(), "the editor is open");
    assert_eq!(links["id"], json!(id), "{links}");
}
