//! The work a frame does while the right-click menu and its strip are open over a large selection, **counted** and never timed: the order buttons ask whether a shape stands beside the
//! selected ones, and the answer costs a walk of the selection and not one walk of the page for each shape selected.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use super::mini_toolbar::{live, right_click_at, strip};
use crate::files::fixture::{boxed, page_with, write};
use crate::support::{Rest, TempDir, Window, fast_window, run_command};

/// A window on a page of one box an inch wide at (3, 5) and `n - 1` small ones along the bottom of the page.
fn window_of(dir: &TempDir, n: u32) -> Window {
    let mut shapes = boxed(1, 3.0, 5.0, 1.0, 1.0);
    for i in 1..n {
        let (across, up) = (f64::from(i % 100), f64::from(i / 100));
        shapes.push_str(&boxed(i + 1, 0.1 * across + 0.1, 0.1 * up + 0.1, 0.05, 0.05));
    }
    let path = write(dir.path(), &format!("boxes-{n}.vsdx"), &page_with(&shapes));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    w
}

/// The shapes read out of the page's lists in one still frame with every one of `n` shapes selected and the strip open.
fn read_in_a_frame(n: u32) -> u64 {
    let dir = TempDir::new("mini-order-cost");
    let mut w = window_of(&dir, n);
    run_command(&mut w, "edit.selectAll", json!({}));
    right_click_at(&mut w, 3.5, 5.5);
    assert_eq!(w.state().selection().len(), n as usize, "every box is selected, and a right click on one of them keeps the selection");
    assert!(strip(&w).is_some(), "the strip is open over the menu");
    assert!(!live(&w, "MiniBringToFront.main"), "no shape is left to move past");
    diacraft_doc::work::reset();
    w.step();
    diacraft_doc::work::list_reads()
}

/// With every shape of the page selected the order buttons are greyed, and knowing it costs twice as much for twice the shapes, not four times.
#[test]
fn a_frame_with_the_strip_open_over_every_shape_does_not_walk_the_page_for_each_of_them() {
    let (small, large) = (read_in_a_frame(100), read_in_a_frame(200));
    assert!(large <= 3 * small, "a still frame reads {small} shapes with 100 selected and {large} with 200");
}
