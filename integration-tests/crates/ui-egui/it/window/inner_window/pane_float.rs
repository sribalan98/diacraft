//! Panes that float over the drawing (`inner_window.rs`): floated by the command, by the title dragged out of the dock and by the menu, moved by the title, sized by the
//! edges, kept whole inside a small window and docked again, with the Shapes window in the same frame.

use egui::{Key, Modifiers, Pos2, Rect, pos2, vec2};
use serde_json::{Value, json};

use diacraft_ui_egui::Pane;

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, button, click, drag, move_to, run_command};

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn double_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false, true, false] {
        button(w, pos, pressed);
    }
    w.rest();
}

fn open(w: &mut Window, pane: &str) {
    run_command(w, "window.pane", json!({"pane": pane, "shown": true}));
}

/// Floats `pane` with the corner and size given, in points of the window.
fn float_at(w: &mut Window, pane: &str, x: f32, y: f32, width: f32, height: f32) {
    run_command(w, "window.paneFloat", json!({"pane": pane, "floating": true, "x": x, "y": y, "width": width, "height": height}));
}

fn docked(w: &Window) -> Value {
    w.state().window_state()["panes"].clone()
}

fn floating(w: &Window) -> Value {
    w.state().window_state()["paneFloating"].clone()
}

/// Whether `r` is whole inside the window.
fn inside(w: &Window, r: Rect) -> bool {
    w.ctx.content_rect().expand(0.5).contains_rect(r)
}

fn selection(w: &Window) -> Value {
    w.state().window_state()["selection"].clone()
}

#[test]
fn a_pane_floats_and_docks_by_the_command() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, "size_position");
    let narrow = rect_of(&w, "canvas").width();
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true}));
    assert_eq!(docked(&w), json!([]), "a pane that floats is in no space");
    assert!(w.state().pane_open(Pane::SizePosition), "and it is open");
    let list = floating(&w);
    assert_eq!(list.as_array().map(Vec::len), Some(1), "{list}");
    assert_eq!(list[0]["pane"], "size_position");
    let pane = rect_of(&w, "pane.size_position");
    assert!(inside(&w, pane), "whole inside the window: {pane:?}");
    assert!(rect_of(&w, "canvas").width() > narrow + 150.0, "the drawing has the dock's room back");
    assert!(pane.intersects(rect_of(&w, "canvas")), "the pane is over the drawing");
    assert!(drawn(&w, "pane.size_position.title") && drawn(&w, "pane.size_position.close"), "with the header a docked pane has");
    // Without `floating` it changes over.
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position"}));
    assert_eq!(docked(&w), json!([["size_position"]]));
    assert_eq!(floating(&w), json!([]));
    assert!((rect_of(&w, "canvas").width() - narrow).abs() < 1.0);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_closed_pane_opens_floating_or_docked_by_the_command() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": true}));
    assert!(w.state().pane_open(Pane::PanZoom) && floating(&w)[0]["pane"] == "pan_zoom");
    run_command(&mut w, "window.pane", json!({"pane": "pan_zoom", "shown": false}));
    assert!(!w.state().pane_open(Pane::PanZoom) && floating(&w) == json!([]));
    run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": false}));
    assert_eq!(docked(&w), json!([["pan_zoom"]]), "a pane docked while closed opens docked");
}

#[test]
fn a_command_names_a_window_it_can_float() {
    let mut w = edit_window([1280.0, 900.0]);
    for bad in [json!({"pane": "nothing"}), json!({"pane": "help"}), json!({}), json!({"pane": "size_position", "x": "far"})] {
        let err = w.state_mut().execute("window.paneFloat", &bad).expect_err("refused");
        assert!(!err.to_string().is_empty(), "{bad}");
    }
    let help = w.state_mut().execute("window.paneFloat", &json!({"pane": "help"})).unwrap_err().to_string();
    assert!(help.contains("stays docked"), "{help}");
    assert_eq!(floating(&w), json!([]));
    // A window the size of a screen, or a place far off it, is held inside.
    float_at(&mut w, "size_position", 1.0e9, -1.0e9, 99999.0, 3.0);
    let r = rect_of(&w, "pane.size_position");
    assert!(inside(&w, r) && r.width() <= 1280.0 && r.height() >= 120.0, "{r:?}");
}

#[test]
fn every_pane_but_help_floats_over_the_drawing() {
    let mut w = edit_window([1280.0, 900.0]);
    let panes: Vec<Pane> = Pane::ALL.into_iter().filter(|p| *p != Pane::Help).collect();
    for pane in &panes {
        run_command(&mut w, "window.paneFloat", json!({"pane": pane.word(), "floating": true}));
        let name = format!("pane.{}", pane.word());
        assert!(drawn(&w, &name) && inside(&w, rect_of(&w, &name)), "{} floats", pane.title());
        assert!(
            drawn(&w, &format!("{name}.title")) && drawn(&w, &format!("{name}.menu")) && drawn(&w, &format!("{name}.close")),
            "{} has its header",
            pane.title()
        );
    }
    assert_eq!(floating(&w).as_array().map(Vec::len), Some(panes.len()));
    assert_eq!(docked(&w), json!([]));
    assert_eq!(w.state().ui_panics(), 0);
    for pane in &panes {
        run_command(&mut w, "window.paneFloat", json!({"pane": pane.word(), "floating": false}));
    }
    assert_eq!(floating(&w), json!([]));
    assert_eq!(docked(&w).as_array().map(Vec::len), Some(panes.len()), "each takes a space of its own");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_title_dragged_out_of_the_dock_floats_the_pane_and_a_double_click_docks_it() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, "size_position");
    let docked_rect = rect_of(&w, "pane.size_position");
    let canvas = rect_of(&w, "canvas");
    let title = rect_of(&w, "pane.size_position.title").center();
    let to = canvas.center();
    drag(&mut w, title, to - title);
    w.rest();
    assert_eq!(docked(&w), json!([]));
    let floated = rect_of(&w, "pane.size_position");
    assert!((floated.size() - docked_rect.size()).length() <= 1.5, "at the size it had: {floated:?} after {docked_rect:?}");
    assert!(floated.contains(to), "under the pointer where it was let go: {floated:?}");
    assert_eq!(w.state().ui_panics(), 0, "a pane floated in the middle of a frame is not drawn in the dock and over the drawing at once");
    // The title moves it, and never past the window's edge. As tall as it was docked, it has more room up than down.
    let title = rect_of(&w, "pane.size_position.title").center();
    drag(&mut w, title, vec2(30.0, -20.0));
    w.rest();
    let moved = rect_of(&w, "pane.size_position");
    assert!((moved.min - floated.min - vec2(30.0, -20.0)).length() <= 2.0, "{moved:?} after {floated:?}");
    let title = rect_of(&w, "pane.size_position.title").center();
    drag(&mut w, title, vec2(0.0, 500.0));
    w.rest();
    let low = rect_of(&w, "pane.size_position");
    assert!(inside(&w, low) && (low.bottom() - w.ctx.content_rect().bottom()).abs() <= 1.0, "{low:?}");
    // A double-click on the title docks it.
    let title = rect_of(&w, "pane.size_position.title").center();
    double_click(&mut w, title);
    assert_eq!(docked(&w), json!([["size_position"]]));
    assert_eq!(floating(&w), json!([]));
    assert_eq!(rect_of(&w, "pane.size_position").size(), docked_rect.size(), "back at the width it had");
}

#[test]
fn a_title_let_go_inside_the_dock_floats_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, "size_position");
    open(&mut w, "pan_zoom");
    let title = rect_of(&w, "pane.size_position.title").center();
    let below = rect_of(&w, "pane.pan_zoom").center();
    drag(&mut w, title, below - title);
    w.rest();
    assert_eq!(floating(&w), json!([]), "only the drawing area floats a pane");
    assert_eq!(docked(&w), json!([["size_position"], ["pan_zoom"]]));
}

#[test]
fn the_menu_floats_a_pane_and_docks_it() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, "drawing_explorer");
    click_on(&mut w, "pane.drawing_explorer.menu");
    assert!(drawn(&w, "pane.menu.float") && !drawn(&w, "pane.menu.dock"));
    click_on(&mut w, "pane.menu.float");
    assert_eq!(floating(&w)[0]["pane"], "drawing_explorer");
    assert_eq!(w.state().ui_panics(), 0, "a pane floated in the middle of a frame is not drawn in the dock and over the drawing at once");
    click_on(&mut w, "pane.drawing_explorer.menu");
    assert!(drawn(&w, "pane.menu.dock") && !drawn(&w, "pane.menu.float"));
    click_on(&mut w, "pane.menu.dock");
    assert_eq!(docked(&w), json!([["drawing_explorer"]]));
    assert_eq!(floating(&w), json!([]));
}

#[test]
fn a_floating_pane_is_sized_by_its_edges_and_stays_over_its_least_size() {
    let mut w = edit_window([1280.0, 900.0]);
    float_at(&mut w, "size_position", 300.0, 120.0, 320.0, 400.0);
    let start = rect_of(&w, "pane.size_position");
    assert!((start.min - pos2(300.0, 120.0)).length() < 1.0 && (start.size() - vec2(320.0, 400.0)).length() < 1.0, "{start:?}");
    // The corner at the bottom right.
    drag(&mut w, start.right_bottom() - vec2(3.0, 3.0), vec2(50.0, 40.0));
    w.rest();
    let grown = rect_of(&w, "pane.size_position");
    assert!((grown.size() - start.size() - vec2(50.0, 40.0)).length() <= 2.0 && (grown.min - start.min).length() < 1.0, "{grown:?}");
    // The left side moves the corner and keeps the right side.
    drag(&mut w, pos2(grown.left() + 2.0, grown.center().y), vec2(-40.0, 0.0));
    w.rest();
    let wider = rect_of(&w, "pane.size_position");
    assert!((wider.left() - (grown.left() - 40.0)).abs() <= 2.0 && (wider.right() - grown.right()).abs() < 1.0, "{wider:?} after {grown:?}");
    // The top side.
    drag(&mut w, pos2(wider.center().x, wider.top() + 2.0), vec2(0.0, 30.0));
    w.rest();
    let lower = rect_of(&w, "pane.size_position");
    assert!((lower.top() - (wider.top() + 30.0)).abs() <= 2.0 && (lower.bottom() - wider.bottom()).abs() < 1.0, "{lower:?}");
    // Dragged in past the least size, it stops there.
    drag(&mut w, pos2(lower.right() - 2.0, lower.center().y), vec2(-900.0, 0.0));
    w.rest();
    assert!((rect_of(&w, "pane.size_position").width() - 200.0).abs() <= 1.0);
    let narrow = rect_of(&w, "pane.size_position");
    let from = pos2(narrow.center().x, narrow.bottom() - 2.0);
    drag(&mut w, from, vec2(0.0, -900.0));
    w.rest();
    assert!((rect_of(&w, "pane.size_position").height() - 120.0).abs() <= 1.0);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_floating_pane_never_leaves_a_small_window_and_can_always_be_docked() {
    let mut w = edit_window([480.0, 320.0]);
    float_at(&mut w, "size_position", 5000.0, 5000.0, 900.0, 900.0);
    let r = rect_of(&w, "pane.size_position");
    assert!(inside(&w, r) && r.width() <= 480.5 && r.height() <= 320.5, "held inside the window: {r:?}");
    float_at(&mut w, "pan_zoom", -300.0, -300.0, 250.0, 200.0);
    assert!(inside(&w, rect_of(&w, "pane.pan_zoom")));
    // The window gets smaller than the pane stands in: it is moved in again, and shrinks to fit.
    let mut big = edit_window([1280.0, 900.0]);
    float_at(&mut big, "size_position", 900.0, 700.0, 340.0, 180.0);
    big.set_size(vec2(600.0, 400.0));
    big.rest();
    let r = rect_of(&big, "pane.size_position");
    assert!(inside(&big, r), "{r:?} in {:?}", big.ctx.content_rect());
    // Whatever its place, it docks.
    run_command(&mut big, "window.paneFloat", json!({"pane": "size_position", "floating": false}));
    assert_eq!(docked(&big), json!([["size_position"]]));
}

#[test]
fn a_pane_closed_while_it_floats_floats_again_where_it_stood() {
    let mut w = edit_window([1280.0, 900.0]);
    float_at(&mut w, "pan_zoom", 400.0, 150.0, 300.0, 350.0);
    let stood = rect_of(&w, "pane.pan_zoom");
    click_on(&mut w, "pane.pan_zoom.close");
    assert!(!w.state().pane_open(Pane::PanZoom) && !drawn(&w, "pane.pan_zoom"));
    open(&mut w, "pan_zoom");
    assert_eq!(floating(&w)[0]["pane"], "pan_zoom");
    assert!((rect_of(&w, "pane.pan_zoom").min - stood.min).length() < 1.0 && (rect_of(&w, "pane.pan_zoom").size() - stood.size()).length() < 1.0);
    // A pane docked and closed opens docked.
    run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": false}));
    run_command(&mut w, "window.pane", json!({"pane": "pan_zoom", "shown": false}));
    open(&mut w, "pan_zoom");
    assert_eq!(docked(&w), json!([["pan_zoom"]]));
}

#[test]
fn a_pane_floated_again_stands_where_it_floated_last() {
    let mut w = edit_window([1280.0, 900.0]);
    float_at(&mut w, "size_position", 420.0, 140.0, 310.0, 330.0);
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": false}));
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true}));
    let r = rect_of(&w, "pane.size_position");
    assert!((r.min - pos2(420.0, 140.0)).length() < 1.0 && (r.size() - vec2(310.0, 330.0)).length() < 1.0, "{r:?}");
    // A second pane steps down from the drawing area's corner, a little to the right of it and below, as the first does when it has never floated.
    run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": true}));
    let (canvas, second) = (rect_of(&w, "canvas"), rect_of(&w, "pane.pan_zoom"));
    assert!((second.min - (canvas.min + vec2(52.0, 28.0))).length() < 1.0, "{second:?} from {canvas:?}");
}

#[test]
fn a_press_on_the_drawing_under_a_floating_pane_does_not_reach_it() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(selection(&w), json!([ids[0]]), "the rectangle is selected");
    let blank = at(&w, 6.5, 4.0);
    // The pane's lower part, which holds no field, lies over a blank place of the page.
    float_at(&mut w, "pan_zoom", blank.x - 100.0, blank.y - 300.0, 300.0, 400.0);
    let pane = rect_of(&w, "pane.pan_zoom");
    assert!(pane.contains(blank), "{pane:?} over {blank:?}");
    click(&mut w, blank);
    w.rest();
    assert_eq!(selection(&w), json!([ids[0]]), "a click on the pane left the selection alone");
    // The same click with the pane docked reaches the page and clears the selection.
    run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": false}));
    let blank = at(&w, 6.5, 4.0);
    click(&mut w, blank);
    w.rest();
    assert_eq!(selection(&w), json!([]), "on the blank page the selection goes");
}

#[test]
fn a_master_let_go_on_a_floating_pane_goes_nowhere() {
    let mut w = edit_window([1280.0, 900.0]);
    let blank = at(&w, 6.5, 4.0);
    float_at(&mut w, "pan_zoom", blank.x - 100.0, blank.y - 300.0, 300.0, 400.0);
    let tile = rect_of(&w, "shapes.tile.Rectangle").center();
    drag(&mut w, tile, blank - tile);
    w.rest();
    assert_eq!(shape_ids(&w).len(), 0, "nothing was dropped on the page under the pane");
    // Let go beside the pane, it lands.
    let beside = at(&w, 4.0, 5.0);
    assert!(!rect_of(&w, "pane.pan_zoom").contains(beside));
    drag(&mut w, tile, beside - tile);
    w.rest();
    assert_eq!(shape_ids(&w).len(), 1);
}

#[test]
fn a_number_typed_in_a_pane_is_sent_when_the_pane_floats() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    open(&mut w, "size_position");
    click_on(&mut w, "pane.size.width");
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "3 in");
    // No Enter: the box still holds the keyboard when the pane floats.
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true}));
    w.rest();
    let width = crate::edit::text::editing::frame_of(&w, id).2;
    assert!((width - 3.0).abs() < 1e-6, "the width typed was sent: {width}");
}

#[test]
fn f6_reaches_each_pane_and_alt_space_opens_its_menu() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, "size_position");
    run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": true}));
    // F6 goes into the Shapes pane first, then to each pane's menu button (the docked pane's, then the floating one's), then back to the drawing.
    key(&mut w, Key::F6, Modifiers::NONE);
    key(&mut w, Key::F6, Modifiers::NONE);
    key(&mut w, Key::Space, Modifiers::ALT);
    assert!(drawn(&w, "pane.menu.float"), "Alt+Space opens the menu of the pane the keyboard is on");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(floating(&w).as_array().map(Vec::len), Some(2), "Float Window, the first row, floated the size and position pane");
    // F6 again goes to the Shapes pane and on to the first button, which is now the floating pane that floated first: its menu offers Dock Window.
    key(&mut w, Key::F6, Modifiers::NONE);
    key(&mut w, Key::F6, Modifiers::NONE);
    key(&mut w, Key::Space, Modifiers::ALT);
    assert!(drawn(&w, "pane.menu.dock"), "the floating pane's menu has Dock Window");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(floating(&w).as_array().map(Vec::len), Some(1));
}

/// Pictures of panes that float, written to the folder `PANE_FLOAT_DUMP` names, for a person to look at: over the drawing, stacked, with a menu open, and held inside a small
/// window, in each theme. Not a test of anything.
#[test]
#[ignore = "writes pictures of floating panes to PANE_FLOAT_DUMP, for a person to look at"]
fn a_look_at_floating_panes() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PANE_FLOAT_DUMP").expect("PANE_FLOAT_DUMP names the folder to write to"));
    for (size, width) in [([1280.0_f32, 800.0_f32], "wide"), ([480.0, 320.0], "small")] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let session = diacraft_testkit::fixtures::landscape_session();
            let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
            let mut w = egui_kittest::Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{width}-{theme}-{name}.png")), paint(w, &textures));
            w.rest();
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            if width == "wide" {
                drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
                open(&mut w, "size_position");
                shot(&w, "1-docked");
                click_on(&mut w, "pane.size_position.menu");
                shot(&w, "2-menu-float");
                click_on(&mut w, "pane.menu.float");
                shot(&w, "3-floating");
                float_at(&mut w, "pan_zoom", 520.0, 160.0, 300.0, 330.0);
                float_at(&mut w, "format_shape", 700.0, 220.0, 320.0, 420.0);
                shot(&w, "4-three-floating");
                click_on(&mut w, "pane.format_shape.menu");
                shot(&w, "5-menu-dock");
            } else {
                float_at(&mut w, "size_position", 5000.0, 5000.0, 900.0, 900.0);
                shot(&w, "1-held-inside");
                float_at(&mut w, "pan_zoom", -300.0, -300.0, 250.0, 200.0);
                shot(&w, "2-two-held-inside");
            }
        }
    }
}
