//! The lists of layers of a page with many: a list lays out the rows in view alone, so what a frame costs does not grow with the layers, and Tab still walks them all.

use egui::{Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::dialogs::enter_key::focus_on;
use crate::edit::text::editing::{edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, elements_named, move_to, press, run_command};

/// A window on a drawing with one rectangle, selected, and `count` layers named `L000` on.
fn with_layers(count: usize) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    for n in 0..count {
        w.state_mut().execute("layer.add", &json!({"name": format!("L{n:03}")})).unwrap();
    }
    w.rest();
    w
}

/// How many rows of the list the last frame drew: the elements named `prefix` with a number after it, and `end`.
fn rows_drawn(w: &Window, prefix: &str, end: &str) -> usize {
    elements_named(w, prefix).iter().filter(|(name, ..)| name.ends_with(end)).count()
}

#[test]
fn the_layer_list_lays_out_only_the_rows_in_view() {
    let mut w = with_layers(200);
    run_command(&mut w, "window.layerProperties", json!({}));
    let drawn = rows_drawn(&w, "layers.row.", ".name");
    assert!((5..=20).contains(&drawn), "{drawn} rows of 200 were laid out");
}

#[test]
fn the_list_of_assign_to_layer_lays_out_only_the_rows_in_view() {
    let mut w = with_layers(200);
    run_command(&mut w, "window.assignLayer", json!({}));
    let drawn = rows_drawn(&w, "assign.layer.", "");
    assert!((5..=20).contains(&drawn), "{drawn} rows of 200 were laid out");
}

#[test]
fn the_layers_of_select_by_type_lay_out_only_the_rows_in_view() {
    let mut w = with_layers(200);
    run_command(&mut w, "window.selectByType", json!({}));
    let drawn = rows_drawn(&w, "select_type.layer.", "");
    assert!(drawn <= 45, "{drawn} rows of 200 were laid out");
}

#[test]
fn tab_walks_the_rows_of_the_layer_list_past_the_edge_of_its_view() {
    let mut w = with_layers(60);
    run_command(&mut w, "window.layerProperties", json!({}));
    focus_on(&mut w, "layers.row.0.name", "L000");
    let reached = (0..400).any(|_| {
        key(&mut w, Key::Tab, Modifiers::NONE);
        w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label()).as_deref() == Some("L040")
    });
    assert!(reached, "Tab did not reach the row of L040");
    let row = w.state().element("layers.row.40.name").expect("the row with the keyboard is drawn").rect;
    let list = w.state().element("layers.list").unwrap().rect;
    assert!(list.expand(1.0).contains_rect(row), "the list did not follow the keyboard: {row:?} outside {list:?}");
}

/// Turns the wheel over the list of the dialog by `points`.
fn wheel(w: &mut Window, points: f32) {
    let at = w.state().element("layers.list").unwrap().rect.center();
    move_to(w, at);
    w.input_mut().events.push(egui::Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, points),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    // A turn of the wheel scrolls over some frames.
    w.run_steps(40);
    w.rest();
}

/// Turns the wheel over the list of Layer Properties until the last row of the 60 is in view.
fn scroll_to_end(w: &mut Window) {
    for _ in 0..20 {
        if w.state().element("layers.row.59.name").is_some() {
            return;
        }
        wheel(w, -1200.0);
    }
    panic!("the list did not scroll to its end");
}

/// Rename... on a row scrolled out of view brings its name box into view and gives it the keyboard; Enter leaves the dialog open with the new name.
#[test]
fn rename_brings_the_name_box_of_a_row_scrolled_out_of_view_into_view() {
    let mut w = with_layers(60);
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.row.0.name");
    scroll_to_end(&mut w);
    assert!(w.state().element("layers.row.0.name").is_none(), "the first row is scrolled out of view");
    press(&mut w, "layers.rename");
    w.rest();
    assert!(w.state().element("layers.row.0.name_edit").is_some(), "Rename... draws the name box");
    let focused = w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label());
    assert_eq!(focused.as_deref(), Some("Layer name"), "the name box has the keyboard");
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "Renamed");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(w.state().layer_properties_open(), "Enter leaves the dialog open");
    assert_eq!(w.state().layer_properties_names().first().map(String::as_str), Some("Renamed"));
}

/// A name box whose row the person scrolled out of view and back is still the one that is typed in.
#[test]
fn the_name_box_of_a_row_scrolled_away_and_back_takes_the_keyboard_again() {
    let mut w = with_layers(60);
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.row.0.name");
    press(&mut w, "layers.rename");
    w.rest();
    wheel(&mut w, -600.0);
    wheel(&mut w, 1200.0);
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "Moved");
    assert_eq!(w.state().layer_properties_names().first().map(String::as_str), Some("Moved"));
}
