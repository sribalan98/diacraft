use std::path::Path;

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::key;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, run_command};

use super::{
    class_in_a_container_session, container_with_a_locked_member_session, flowchart_session,
    flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session, flowchart_with_a_locked_lane_of_shapes_session,
    flowchart_with_a_locked_lane_session, flowchart_with_a_locked_shape_in_a_lane_session, flowchart_with_free_shapes_in_its_lanes_session,
    list_session, locked_list_session, press,
};

pub(super) fn window(session: Session) -> (Window, Textures) {
    let textures = Textures::default();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder()
        .with_size([1280.0, 900.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();
    (w, textures)
}

/// A list with its own `LockDelete`, before and after the Delete key.
pub(super) fn a_list_locked_against_deletion(dir: &Path) {
    let (session, list, _) = locked_list_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("4-a-list-locked-against-deletion-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("5-delete-of-a-list-locked-against-deletion.png"), paint(&w, &textures));
}

/// A container with a locked member, selected, and after the Delete key and after Cut: the frame and the free member go and the locked member stays.
pub(super) fn a_container_with_a_locked_member(dir: &Path) {
    for cut in [false, true] {
        let (session, container, _, _) = container_with_a_locked_member_session(true);
        let (mut w, textures) = window(session);
        run_command(&mut w, "edit.select", json!({"ids": [container]}));
        w.rest();
        if !cut {
            save_png(&dir.join("6-a-container-with-a-locked-member-selected.png"), paint(&w, &textures));
        }
        press(&mut w, cut);
        w.rest();
        let name = if cut { "8-cut-of-the-container.png" } else { "7-delete-of-the-container.png" };
        save_png(&dir.join(name), paint(&w, &textures));
    }
}

/// A list with a locked item, selected, and after the Delete key: the free items go and the list and the locked item stay.
pub(super) fn a_list_with_a_locked_item(dir: &Path) {
    let (session, list, _) = list_session(false, &[1]);
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("9-a-list-with-a-locked-item-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("10-delete-of-a-list-with-a-locked-item.png"), paint(&w, &textures));
}

/// A flowchart's frame with a locked lane, selected and after the Delete key; then Select All and the Delete key.
pub(super) fn a_flowchart_frame_with_a_locked_lane(dir: &Path) {
    let (session, frame, _, _) = flowchart_with_a_locked_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("11-a-flowchart-frame-with-a-locked-lane-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("12-delete-of-a-flowchart-frame-with-a-locked-lane.png"), paint(&w, &textures));
    let (session, _, _, _) = flowchart_with_a_locked_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("13-select-all-then-delete.png"), paint(&w, &textures));
}

/// A flowchart's list of lanes with no locked shape, selected, and after the Delete key.
pub(super) fn a_flowchart_list_of_lanes_with_no_locked_shape(dir: &Path) {
    let (session, _, list, _) = flowchart_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("14-a-list-of-lanes-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("15-delete-of-a-list-of-lanes.png"), paint(&w, &textures));
}

/// A flowchart with a locked rectangle in a free lane, the list of lanes selected and after the Delete key; the frame likewise; then Select All and the Delete key.
pub(super) fn a_flowchart_with_a_locked_shape_in_a_lane(dir: &Path) {
    for (frame_selected, before, after) in [
        (false, "16-a-list-of-lanes-with-a-locked-shape-in-a-lane.png", "17-delete-of-that-list.png"),
        (true, "18-the-frame-selected.png", "19-delete-of-the-frame.png"),
    ] {
        let (session, frame, list, _, _) = flowchart_with_a_locked_shape_in_a_lane_session();
        let (mut w, textures) = window(session);
        run_command(&mut w, "edit.select", json!({"ids": [if frame_selected { frame } else { list }]}));
        w.rest();
        save_png(&dir.join(before), paint(&w, &textures));
        key(&mut w, Key::Delete, Modifiers::NONE);
        w.rest();
        save_png(&dir.join(after), paint(&w, &textures));
    }
    let (session, _, _, _, _) = flowchart_with_a_locked_shape_in_a_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("20-select-all-then-delete-with-a-locked-shape-in-a-lane.png"), paint(&w, &textures));
}

/// A flowchart's frame round a locked lane that holds shapes, selected and after the Delete key.
pub(super) fn a_flowchart_frame_round_a_locked_lane_of_shapes(dir: &Path) {
    let (session, frame, _, _, _) = flowchart_with_a_locked_lane_of_shapes_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("21-a-frame-with-a-locked-lane-of-shapes-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("22-delete-of-that-frame.png"), paint(&w, &textures));
}

/// Select All and the Delete key on a flowchart with a locked lane and a free rectangle in each lane.
pub(super) fn select_all_on_a_flowchart_with_a_locked_lane_and_free_shapes(dir: &Path) {
    let (session, _, _, _, _) = flowchart_with_free_shapes_in_its_lanes_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    save_png(&dir.join("23-select-all-with-free-shapes-in-the-lanes.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("24-delete-of-that-selection.png"), paint(&w, &textures));
}

/// A flowchart with a locked lane and a locked rectangle in the free one, the frame selected and after the Delete key; then Select All and the Delete key.
pub(super) fn a_flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one(dir: &Path) {
    let (session, frame, _, _, _) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("25-a-frame-with-a-locked-lane-and-a-locked-rectangle-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("26-delete-of-that-frame.png"), paint(&w, &textures));
    let (session, _, _, _, _) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("27-select-all-then-delete-on-that-flowchart.png"), paint(&w, &textures));
}

/// A container round a Class with one locked Member, selected and after the Delete key: the Member stays and is selected.
pub(super) fn a_container_round_a_class_with_a_locked_member(dir: &Path) {
    let (session, container, _, _) = class_in_a_container_session(&[0]);
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [container]}));
    w.rest();
    save_png(&dir.join("28-a-container-round-a-class-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("29-delete-of-that-container.png"), paint(&w, &textures));
}
