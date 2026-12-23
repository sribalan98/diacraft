//! Real Text Block pointer gestures on fresh native connector labels.

use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::draw::connector_path;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{CursorIcon, Pos2, pos2, vec2};
use serde_json::json;

use crate::edit::text::editing::{at, click_at};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, button, fast_window_with, move_to, run_command};

const LABEL: &str = "Route label";
const SHIFT: (f64, f64) = (0.350, 0.290);

fn fixture(straight: bool) -> (Window, Textures) {
    // The legacy catalogue holds 0.2.5's Rectangle; a drawing keeps the master it dropped, so it is needed for the drops alone.
    let _legacy = diacraft_engine::stencil::synthetic::legacy::install();
    let mut session = Session::new();
    let mut run = |cmd, params| session.execute(cmd, &params).unwrap_or_else(|e| panic!("{cmd}: {e}"));
    run("file.new", json!({"units":"us"}));
    run("page.size", json!({"preset":"a4"}));
    // 0.2.5's Rectangle, whose connection points the connector's glue names (0.2.6's Rectangle has points of its own).
    run("shape.drop", json!({"master":"legacy.rectangle","page":1,"x":3,"y":6.1}));
    run("shape.drop", json!({"master":"legacy.rectangle","page":1,"x":7.9,"y":4.3}));
    run("connector.add", json!({"from":{"id":1,"point":3},"to":{"id":2,"point":1}}));
    if straight {
        run("connector.style", json!({"style":"straight","ids":[3]}));
    } else {
        run("connector.edit_path", json!({"id":3,"leg":1,"to":3.897638}));
    }
    run("shape.set_text", json!({"id":3,"text":LABEL}));
    run("text.format", json!({"ids":[3],"color":"#803865"}));
    run("snap.set", json!({"snap":false}));
    let textures = Textures::default();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window_with(app, [1440.0, 1000.0], textures.clone());
    run_command(&mut w, "view.zoom", json!({"percent":100}));
    (w, textures)
}

fn undo_count(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn pointer_drag(w: &mut Window, from: Pos2, to: Pos2, undo_before: usize) {
    move_to(w, from);
    button(w, from, true);
    for i in 1..=4 {
        move_to(w, from + (to - from) * (i as f32 / 4.0));
    }
    assert_eq!(undo_count(w), undo_before, "pointer motion only previews the edit");
    button(w, to, false);
    w.rest();
}

/// Start on a pixel the app actually drew as text, independent of the model rectangle or hit region.
fn rendered_label(w: &mut Window, textures: &Textures, pin: Pos2, name: &str) -> Pos2 {
    w.advance(Duration::from_secs(1));
    w.rest();
    assert_eq!(w.state().picture_state()["shown"]["rough"], false);
    let frame = paint(w, textures);
    if let Some(dir) = std::env::var_os("DIACRAFT_LABELDRAG_FRAMES") {
        save_png(&std::path::PathBuf::from(dir).join(format!("{name}.png")), frame.clone());
    }
    let ppp = w.ctx.pixels_per_point();
    frame
        .2
        .iter()
        .enumerate()
        .filter_map(|(i, color)| {
            let ink = [128.0, 56.0, 101.0].into_iter().zip(color).all(|(want, got)| (want - *got * 255.0).abs() < 16.0);
            let pos = pos2(((i % frame.0) as f32 + 0.5) / ppp, ((i / frame.0) as f32 + 0.5) / ppp);
            ink.then_some(pos)
        })
        .min_by(|a, b| a.distance_sq(pin).total_cmp(&b.distance_sq(pin)))
        .expect("the connector label is visible in the rendered canvas")
}

fn cursor(w: &mut Window, at: Pos2) -> CursorIcon {
    for _ in 0..3 {
        move_to(w, at);
    }
    w.output().platform_output.cursor_icon
}

fn assert_pin(got: (f64, f64), want: (f64, f64)) {
    assert!((got.0 - want.0).hypot(got.1 - want.1) < 1e-3, "label pin {got:?}, expected {want:?}");
}

fn check_drag(straight: bool, pin: (f64, f64), name: &str) {
    let (mut w, textures) = fixture(straight);
    let route_before = connector_path(w.state().session().document().unwrap(), 1, 3).unwrap();
    assert_eq!(route_before.points.len(), if straight { 2 } else { 4 });
    run_command(&mut w, "tool.text_block", json!({}));
    assert_eq!(w.state().tool().name(), "text_block");
    let pick = route_before.points[0];
    let next = route_before.points[1];
    click_at(&mut w, pick.0 + (next.0 - pick.0) * 0.7, pick.1 + (next.1 - pick.1) * 0.7);
    assert_eq!(w.state().selection(), [3]);
    let before = w.state().text_block_shown().unwrap();
    assert_pin(before.pin, pin);
    assert!(before.corners.iter().all(|c| (c.1 - before.pin.1).abs() < 1e-8), "pristine model corners: {:?}", before.corners);
    let screen_pin = at(&w, pin.0, pin.1);
    let from = rendered_label(&mut w, &textures, screen_pin, &format!("{name}-before"));
    let want = (pin.0 + SHIFT.0, pin.1 + SHIFT.1);
    let to = from + (at(&w, want.0, want.1) - screen_pin);
    let steps = undo_count(&w);
    pointer_drag(&mut w, from, to, steps);
    let after = w.state().text_block_shown().unwrap();
    eprintln!("{name} start {from:?} pin {:?} -> {:?}, undo {steps} -> {}", before.pin, after.pin, undo_count(&w));
    assert_pin(after.pin, want);
    assert_eq!(cursor(&mut w, to), CursorIcon::Move);
    assert_eq!(undo_count(&w), steps + 1, "one pointer release, one undo step");
    assert!(after.corners.iter().all(|c| (c.1 - after.pin.1).abs() < 1e-8), "the gesture gives the block no height");
    assert_eq!(after.direction, before.direction);
    let doc = w.state().session().document().unwrap();
    assert_eq!(connector_path(doc, 1, 3).unwrap().points, route_before.points);
    assert_eq!(doc.page(1).unwrap().connects.len(), 2);
    let moved_pin = at(&w, want.0, want.1);
    rendered_label(&mut w, &textures, moved_pin, &format!("{name}-after"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_pin(w.state().text_block_shown().unwrap().pin, pin);
    assert_eq!(undo_count(&w), steps);
    run_command(&mut w, "edit.redo", json!({}));
    assert_pin(w.state().text_block_shown().unwrap().pin, want);
    let dir = TempDir::new("connector-label-drag");
    let path = dir.file("dragged.diacraft");
    w.state_mut().execute("file.save_as", &json!({"path":path})).unwrap();
    let mut reopened = Session::new();
    reopened.execute("file.open", &json!({"path":path})).unwrap();
    let doc = reopened.document().unwrap();
    assert_pin(diacraft_engine::draw::text_block_place(doc, 1, 3).unwrap().pin, want);
    assert_eq!(connector_path(doc, 1, 3).unwrap().points, route_before.points);
    assert_eq!(doc.page(1).unwrap().connects.len(), 2);
}

#[test]
fn a_pristine_straight_connector_label_can_be_dragged() {
    check_drag(true, (5.45, 5.2), "straight");
}

#[test]
fn a_pristine_asymmetric_bend_label_can_be_dragged() {
    check_drag(false, (4.55, 4.3), "bend");
}

#[test]
fn a_collapsed_block_leaves_the_route_blank_canvas_and_adjacent_shape_clickable() {
    let (mut w, _) = fixture(false);
    run_command(&mut w, "shape.draw", json!({"page":1,"tool":"rectangle","points":[[4.78,4.27],[4.90,4.35]]}));
    let pick_connector = |w: &mut Window| {
        click_at(w, 3.897638, 5.2);
        assert_eq!(w.state().selection(), [3]);
    };
    run_command(&mut w, "tool.text_block", json!({}));
    pick_connector(&mut w);
    let pin = w.state().text_block_shown().unwrap().pin;
    let steps = undo_count(&w);
    for (point, selected) in [((5.65, 4.3), &[3][..]), ((5.65, 4.37), &[][..]), ((4.83, 4.31), &[4][..])] {
        let from = at(&w, point.0, point.1);
        assert_eq!(cursor(&mut w, from), CursorIcon::Crosshair, "{point:?}");
        pointer_drag(&mut w, from, from + vec2(25.0, -30.0), steps);
        assert_eq!(w.state().selection(), selected, "{point:?}");
        assert_eq!(undo_count(&w), steps);
        pick_connector(&mut w);
        assert_pin(w.state().text_block_shown().unwrap().pin, pin);
    }

    run_command(&mut w, "shape.set_text", json!({"id":3,"text":""}));
    let steps = undo_count(&w);
    let empty = at(&w, pin.0, pin.1 + 0.02);
    assert_eq!(cursor(&mut w, empty), CursorIcon::Crosshair);
    pointer_drag(&mut w, empty, empty + vec2(25.0, -30.0), steps);
    assert_eq!(undo_count(&w), steps, "empty connector has no draggable label body");
}

#[test]
fn the_rotation_handle_of_a_collapsed_connector_block_still_turns_the_label() {
    let (mut w, _) = fixture(true);
    run_command(&mut w, "tool.text_block", json!({}));
    click_at(&mut w, 4.60, 5.65);
    let before = w.state().text_block_shown().unwrap();
    let pin = at(&w, before.pin.0, before.pin.1);
    let from = pin + vec2(0.0, -24.0);
    let to = pin + vec2(12.0, -12.0 * 3.0_f32.sqrt());
    let steps = undo_count(&w);
    assert_eq!(cursor(&mut w, from), CursorIcon::Grab);
    pointer_drag(&mut w, from, to, steps);
    let after = w.state().text_block_shown().unwrap();
    assert_pin(after.pin, before.pin);
    assert!((after.direction + 30.0).abs() < 1e-3, "30° clockwise: {}", after.direction);
    assert_eq!(undo_count(&w), steps + 1);
    super::undo(&mut w);
    assert_eq!(w.state().text_block_shown().unwrap(), before);
}
