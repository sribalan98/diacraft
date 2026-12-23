//! The Layer color row of Layer Properties: its boxes are named and say which is chosen, the keyboard reaches and chooses them
//! with a layer selected, and with no layer selected they are disabled and Tab passes them.

use diacraft_engine::formatting::Rgb;
use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{edit_window, key};
use crate::support::{Rest, Window, press, run_command};

use super::layers::usable;

/// A window on a new drawing with one layer and Layer Properties open; with `selected` the layer's row is chosen.
fn properties_with_a_layer(selected: bool) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "layer.add", json!({"name": "Walls"}));
    run_command(&mut w, "window.layerProperties", json!({}));
    if selected {
        press(&mut w, "layers.row.0.name");
        w.rest();
    }
    w
}

/// The accessible names of the row's boxes: None, then the 16 colours of the page's table.
fn box_names(w: &Window) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let mut names = vec!["Layer color none".to_owned()];
    names.extend((0..16).map(|i| {
        let colour = doc.color(i).unwrap_or_else(|| panic!("the colour table has no colour {i}"));
        format!("Layer color {}", Rgb(colour.r, colour.g, colour.b).hex())
    }));
    names
}

/// The chosen boxes among `names`, as the screen reader sees them.
fn chosen_boxes(w: &Window, names: &[String]) -> Vec<String> {
    names.iter().filter(|name| w.get_by_label(name).accesskit_node().toggled() == Some(Toggled::True)).cloned().collect()
}

/// The label of the widget that has the keyboard, if any.
fn focused_label(w: &Window) -> Option<String> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label())
}

/// Tabs until a box whose name `pick` accepts has the keyboard.
fn tab_to_box(w: &mut Window, names: &[String], pick: impl Fn(&str) -> bool) -> String {
    for _ in 0..80 {
        key(w, Key::Tab, Modifiers::NONE);
        if let Some(label) = focused_label(w)
            && names.iter().any(|name| name == &label)
            && pick(&label)
        {
            return label;
        }
    }
    panic!("Tab did not reach the box wanted");
}

/// The accessibility node at the rectangle the control channel has for `name`.
fn node_at<'a>(w: &'a Window, name: &str) -> egui_kittest::Node<'a> {
    let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    w.query_all(By::new().predicate(|node| node.bounding_box().is_some()))
        .find(|node| (node.rect().center() - rect.center()).length() < 0.5)
        .unwrap_or_else(|| panic!("no accessibility node is at {name}"))
}

#[test]
fn with_a_layer_selected_the_colour_boxes_are_named_chosen_and_changed_by_the_keyboard() {
    let mut w = properties_with_a_layer(true);
    let names = box_names(&w);
    assert_eq!(names.len(), 17);
    assert!(usable(&w, "layers.colour.none"));
    for k in 0..16 {
        assert!(usable(&w, &format!("layers.colour.{k}")), "layers.colour.{k} is live with a layer selected");
    }
    for name in &names {
        let node = w.get_by_label(name);
        assert_eq!(node.accesskit_node().role(), Role::RadioButton, "{name} is a radio button");
        assert!(!node.accesskit_node().is_disabled(), "{name} is live with a layer selected");
    }
    assert_eq!(chosen_boxes(&w, &names), ["Layer color none"], "one box is chosen, the None the layer starts with");
    let by_space = tab_to_box(&mut w, &names, |name| name != "Layer color none");
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(chosen_boxes(&w, &names), vec![by_space.clone()], "Space chose the box the keyboard reached");
    let by_enter = tab_to_box(&mut w, &names, |name| name != by_space);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(chosen_boxes(&w, &names), [by_enter], "Enter chose the box the keyboard reached");
    assert!(w.state().layer_properties_open(), "Enter on a box is not the dialog's OK");
}

#[test]
fn without_a_selected_layer_the_colour_boxes_are_disabled_and_tab_passes_them() {
    let mut w = properties_with_a_layer(false);
    let names = box_names(&w);
    assert_eq!(names.len(), 17);
    let mut areas = vec![w.state().element("layers.colour.none").unwrap().rect];
    for k in 0..16 {
        areas.push(w.state().element(&format!("layers.colour.{k}")).unwrap().rect);
    }
    for k in 0..areas.len() {
        let key = if k == 0 { "layers.colour.none".to_owned() } else { format!("layers.colour.{}", k - 1) };
        assert!(node_at(&w, &key).accesskit_node().is_disabled(), "{key} says disabled with no layer selected");
    }
    assert!(!usable(&w, "layers.colour.none"));
    for k in 0..16 {
        assert!(!usable(&w, &format!("layers.colour.{k}")), "layers.colour.{k} is greyed with no layer selected");
    }
    // Tab walks the dialog's live controls and never stops at a box of the row.
    let mut first = None;
    let mut stops = 0;
    for _ in 0..200 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        let Some(id) = w.ctx.memory(|m| m.focused()) else { continue };
        if first == Some(id) {
            break;
        }
        first.get_or_insert(id);
        stops += 1;
        let area = w.query_all(By::new().predicate(|node| node.is_focused())).next().map(|node| node.rect());
        if let Some(area) = area {
            assert!(
                !areas.iter().any(|box_rect| (box_rect.center() - area.center()).length() < 0.5),
                "Tab stopped at a Layer color box at {area:?} with no layer selected"
            );
        }
    }
    assert!(stops > 0, "Tab reaches the dialog's live controls");
    for name in &names {
        let node = w.get_by_label(name);
        assert_eq!(node.accesskit_node().role(), Role::RadioButton, "{name}");
        assert!(node.accesskit_node().is_disabled(), "{name} says disabled");
    }
}
