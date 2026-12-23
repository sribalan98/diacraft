//! The dynamic grid inside a container, as a person meets it: a shape dragged into a container is pulled to the lines of the room the container leaves for its members, the preview
//! draws the line the length of the container's box, and the release is the preview. The window draws the engine's marks and no rule of its own, so the test drives the pointer and
//! reads the preview and the document the commands changed. With `SNAP_CONTAINER_EVIDENCE` set to a folder, the frame at the end of the drag is painted there as a picture.

use diacraft_engine::draw::container::read_rooms;
use diacraft_engine::snap::{Axis, Target};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::edit::snapping::Mark;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use crate::edit::guides::guides::{bounds, near, page_id, press_and_drag};
use crate::edit::text::editing::at;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, button, fast_window_with, run_command};

/// A window on a new drawing at 100% zoom whose frames are painted into `textures`.
fn window(textures: &Textures) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

/// The `ID` a command made, by the command.
fn made(w: &mut Window, command: &str, params: serde_json::Value) -> u32 {
    let answer = w.state_mut().execute(command, &params).unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn a_shape_dragged_into_a_container_is_pulled_to_the_line_of_its_room_and_the_preview_is_the_release() {
    let textures = Textures::default();
    let mut w = window(&textures);
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false, "guides": false, "dynamic_grid": true}));
    let page = page_id(&w);
    let container = made(&mut w, "container.add", json!({"x": 4.0, "y": 4.25, "width": 5.0, "height": 4.0, "page": page}));
    let rooms = read_rooms(w.state().session().document().unwrap(), page).unwrap();
    let room = rooms.list.iter().find(|r| r.id == container).expect("the container leaves a room");
    let (outer, inner) = (room.outer, room.inner.expect("a room"));
    // A rectangle outside the container, dragged in so that its left side would be 0.05 inch inside the room's left line, and its middle is far from every line of the room.
    let start = (8.5, 4.0);
    let rect = made(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": start.0, "y": start.1}));
    let (x0, _, x1, _) = bounds(&w, rect);
    let half = (x1 - x0) / 2.0;
    let end = (inner.x0 + 0.05 + half, inner.y0 + 0.9);
    let (from, to) = (at(&w, start.0, start.1), at(&w, end.0, end.1));
    press_and_drag(&mut w, from, to);
    let preview = w.state().drag_preview().unwrap();
    assert!(preview.snap, "the release is sent with snap: {preview:?}");
    let delta = preview.delta.unwrap();
    assert!(near(delta.0, end.0 - start.0 - 0.05, 1e-6), "the left side lands on the room's line: {delta:?} {inner:?}");
    let line = preview.marks.iter().find_map(|m| match m {
        Mark::Line { axis: Axis::X, normal: None, at: x, from, to, targets, shape, hit: true, .. } if near(*x, inner.x0, 1e-6) => {
            Some((*from, *to, targets.clone(), *shape))
        }
        _ => None,
    });
    let (a, b, targets, shape) = line.unwrap_or_else(|| panic!("a line at the room's left: {:?}", preview.marks));
    assert!(targets.contains(&Target::PageMargin) && shape == Some(container), "{targets:?} {shape:?}");
    assert!(
        near(a.1.min(b.1), outer.y0, 1e-6) && near(a.1.max(b.1), outer.y1, 1e-6),
        "the line runs the length of the container's box: {a:?} {b:?} {outer:?}"
    );
    if let Some(dir) = std::env::var_os("SNAP_CONTAINER_EVIDENCE") {
        // One more frame, so that the picture is the frame of the preview just read, and the marks beside it.
        w.step();
        let dir = std::path::Path::new(&dir);
        std::fs::write(dir.join("container-lines.marks.txt"), format!("{:#?}", w.state().drag_preview().unwrap().marks)).unwrap();
        save_png(&dir.join("container-lines.png"), paint(&w, &textures));
    }
    button(&mut w, to, false);
    w.rest();
    let after = bounds(&w, rect);
    assert!(near(after.0, inner.x0, 1e-6), "the shape is where the preview put it: {after:?} {inner:?}");
}
