//! The window's part of a master's catalogue data. A right click on a shape puts the items its Actions rows hold above the usual rows (item 1)
//! and those whose text starts with a percent sign below them, the items whose effect is not known are greyed, Properties opens the Shape Data window, and the Shapes window lists the size a drop on the page on view would have.

use egui::{Key, Modifiers, Pos2};
use serde_json::json;

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, shape_ids};
use crate::support::{Rest, Window, click, elements_named, move_to, run_command};

const MM25: f64 = 25.0 / 25.4;
const MM15: f64 = 15.0 / 25.4;

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn element(w: &Window, name: &str) -> (egui::Rect, bool) {
    let e = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", elements_named(w, "menu.")));
    (e.rect, e.enabled)
}

fn press_element(w: &mut Window, name: &str) {
    let rect = element(w, name).0;
    click(w, rect.center());
    w.rest();
}

/// A window on a new drawing with the flowchart's masters in the Shapes window.
fn flowchart_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    assert!(w.state_mut().show_stencil("flowchart"));
    w.rest();
    w
}

fn frame_size(w: &Window, id: u32) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let f = diacraft_engine::draw::shape_frame(doc, page, id).unwrap();
    (f.width, f.height)
}

fn listed_decision(w: &mut Window) -> (f64, f64) {
    let list = w.state_mut().stencil_list();
    let flowchart = list.iter().find(|s| s.id == "flowchart").unwrap();
    let m = flowchart.masters.iter().find(|m| m.id == "decision").unwrap();
    (m.width, m.height)
}

#[test]
fn a_right_click_on_a_decision_shows_properties_below_the_usual_rows_and_not_its_hidden_rows() {
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    // The two resize rows are hidden on a fresh drop.
    assert_eq!(elements_named(&w, "menu.ShapeAction.").len(), 1, "{:?}", elements_named(&w, "menu."));
    let (properties, enabled) = element(&w, "menu.ShapeAction.Row_1");
    assert!(enabled);
    let (data, _) = element(&w, "menu.CanvasData");
    assert!(properties.min.y >= data.max.y, "the item with the percent sign is below the whole standard block");
    assert!(w.state().window_state()["panes"].as_array().unwrap().is_empty());
    press_element(&mut w, "menu.ShapeAction.Row_1");
    assert_eq!(w.state().window_state()["panes"], json!([["shape_data"]]), "Properties opens the Shape Data window");
    assert!(elements_named(&w, "menu.").is_empty(), "the menu closed");
}

#[test]
fn a_shape_with_no_actions_has_only_the_usual_rows() {
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Multiple Documents", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(elements_named(&w, "menu.ShapeAction.").is_empty(), "{:?}", elements_named(&w, "menu."));
    assert!(w.state().element("menu.CanvasCut").is_some());
}

#[test]
fn a_right_click_off_every_shape_shows_no_actions() {
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let empty = at(&w, 8.0, 2.0);
    right_click(&mut w, empty);
    assert!(elements_named(&w, "menu.ShapeAction.").is_empty(), "{:?}", elements_named(&w, "menu."));
    key(&mut w, Key::Escape, Modifiers::NONE);
}

#[test]
fn a_call_from_a_program_opens_no_window() {
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let answer = w.state_mut().execute("shape.run_action", &json!({"id": id, "row": "Row_1"})).unwrap();
    assert_eq!(answer["opens"], "shape_data");
    w.rest();
    assert!(w.state().window_state()["panes"].as_array().unwrap().is_empty(), "programmatic calls never open dialogs");
}

#[test]
fn the_shapes_window_lists_the_size_of_the_page_on_view_and_a_drag_makes_it() {
    let mut w = flowchart_window();
    assert_eq!(listed_decision(&mut w), (1.0, 0.75));
    run_command(&mut w, "page.add", json!({}));
    let id = u64::from(w.state().session().document().unwrap().pages.get(1).unwrap().id);
    run_command(&mut w, "page.scale", json!({"page": id, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    run_command(&mut w, "page.select", json!({"id": id}));
    let (width, height) = listed_decision(&mut w);
    assert!((width - MM25).abs() < 1e-9 && (height - MM15).abs() < 1e-9, "the metric size on a metric page: {width} by {height}");
    drag_tile_to(&mut w, "Decision", 4.0, 4.0);
    let doc = w.state().session().document().unwrap();
    let shape = doc.pages.get(1).unwrap().shapes.get(0).unwrap().id;
    let f = diacraft_engine::draw::shape_frame(doc, u32::try_from(id).unwrap(), shape).unwrap();
    assert!((f.width - MM25).abs() < 1e-9 && (f.height - MM15).abs() < 1e-9, "{} by {}", f.width, f.height);
    run_command(&mut w, "page.select", json!({"id": 1}));
    assert_eq!(listed_decision(&mut w), (1.0, 0.75), "and the US size on the US page");
    drag_tile_to(&mut w, "Decision", 4.0, 4.0);
    let first = shape_ids(&w)[0];
    assert_eq!(frame_size(&w, first), (1.0, 0.75));
}
