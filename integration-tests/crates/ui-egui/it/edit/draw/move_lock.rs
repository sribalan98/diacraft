//! In the window: a drag, an arrow key and Size & Position's X and Y leave a shape on the axis its `LockMoveX` or `LockMoveY`
//! holds. A move that moves nothing is no undo step, and the status bar tells the engine's words. The window holds no rule of its own: it sends the move and shows the answer.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value, WriteOrigin};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{click_at, drag_with, frame_of, key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, fast_window, run_command};

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn pin_of(w: &Window, id: u32) -> (f64, f64) {
    let f = frame_of(w, id);
    (f.0 + f.2 / 2.0, f.1 + f.3 / 2.0)
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or("").to_owned()
}

/// A window at 100% on a rectangle dropped at (4, 5) with its pin at its middle, holding 1 in each of the lock cells `cells` (made as a file holds them: a shape of a new
/// drawing holds no `Protection` cell, and `sheet.set_cell` makes none), and selected.
fn locked_shape(cells: &[&str]) -> (Window, u32) {
    let (s, id) = locked_session(cells);
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    w.rest();
    (w, id)
}

/// The session of [`locked_shape`]: the rectangle and its lock cells. → the session and the rectangle.
fn locked_session(cells: &[&str]) -> (diacraft_engine::Session, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let cells: Vec<String> = cells.iter().map(|c| (*c).to_owned()).collect();
    s.edit("test: the lock cells", move |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        for cell in &cells {
            d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(Value::from_text("1")), WriteOrigin::Drawing).unwrap();
        }
        Ok(())
    })
    .unwrap();
    (s, id)
}

/// A drag of a shape locked both ways leaves it where it was, makes no undo step, and the status bar says why.
#[test]
fn a_drag_of_a_shape_locked_both_ways_leaves_it_and_says_why() {
    let (mut w, id) = locked_shape(&["LockMoveX", "LockMoveY"]);
    let (before, was) = (steps(&w), frame_of(&w, id));
    drag_with(&mut w, (4.0, 5.0), (5.5, 3.5), Modifiers::NONE);
    assert_eq!(frame_of(&w, id), was, "the shape stays");
    assert_eq!(steps(&w), before, "no undo step");
    assert!(notice(&w).contains("is locked against moving"), "the status bar: {:?}", notice(&w));
    assert_eq!(w.state().selection(), [id]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A drag of a shape locked left and right moves it up or down only, in one undo step.
#[test]
fn a_drag_of_a_shape_locked_left_and_right_moves_it_up_only() {
    let (mut w, id) = locked_shape(&["LockMoveX"]);
    let (before, was) = (steps(&w), pin_of(&w, id));
    drag_with(&mut w, (4.0, 5.0), (5.5, 6.5), Modifiers::NONE);
    let now = pin_of(&w, id);
    assert!((now.0 - was.0).abs() < 1e-9, "not sideways: {now:?}, was {was:?}");
    assert!(now.1 > was.1 + 1.0, "up: {now:?}, was {was:?}");
    assert_eq!(steps(&w), before + 1);
    assert!(notice(&w).contains("is locked against moving left and right"), "the status bar: {:?}", notice(&w));
}

/// The arrow keys do nothing along a locked axis (no undo step, and the status bar says why) and nudge along the free one.
#[test]
fn the_arrow_keys_do_nothing_along_a_locked_axis_and_nudge_along_the_free_one() {
    let (mut w, id) = locked_shape(&["LockMoveX"]);
    let (before, was) = (steps(&w), frame_of(&w, id));
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    assert_eq!((steps(&w), frame_of(&w, id)), (before, was), "left and right do nothing");
    assert!(notice(&w).contains("is locked against moving left and right"), "the status bar: {:?}", notice(&w));
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    let now = frame_of(&w, id);
    assert!(now.0 == was.0 && now.1 > was.1, "up nudges: {now:?}, was {was:?}");
    assert_eq!(steps(&w), before + 1);
}

/// Size & Position's X on a shape locked left and right leaves it, with no undo step and the engine's words; its Y moves it.
#[test]
fn size_and_position_x_leaves_a_shape_locked_left_and_right_and_y_moves_it() {
    let (mut w, id) = locked_shape(&["LockMoveX"]);
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    let type_in = |w: &mut Window, name: &str, text: &str| {
        let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
        click(w, at);
        w.rest();
        key(w, Key::A, ctrl());
        type_text(w, text);
        key(w, Key::Enter, Modifiers::NONE);
    };
    let (before, was) = (steps(&w), pin_of(&w, id));
    type_in(&mut w, "pane.size.x", "6.5");
    assert_eq!((steps(&w), pin_of(&w, id)), (before, was), "X leaves it");
    assert!(notice(&w).contains("is locked against moving left and right"), "the status bar: {:?}", notice(&w));
    type_in(&mut w, "pane.size.y", "2");
    let now = pin_of(&w, id);
    assert!((now.0 - was.0).abs() < 1e-9 && (now.1 - 2.0).abs() < 1e-6, "Y moves it: {now:?}");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A click elsewhere, so that the drag tests above begin from a selection the window made itself.
#[test]
fn a_shape_locked_both_ways_is_still_selected_by_a_click() {
    let (mut w, id) = locked_shape(&["LockMoveX", "LockMoveY"]);
    click_at(&mut w, 8.0, 2.0);
    assert!(w.state().selection().is_empty());
    click_at(&mut w, 4.0, 5.0);
    assert_eq!(w.state().selection(), [id], "a lock against moving does not bar selecting");
}

/// Pictures of the window after a drag of a shape locked both ways and after Size & Position's X on a shape locked left and right, written to the folder
/// `MOVE_LOCK_DUMP` names, for a person to look at the status bar's words. Not a test of anything.
#[test]
#[ignore = "writes pictures of the window to MOVE_LOCK_DUMP, for a person to look at"]
fn a_look_at_the_words_of_a_move_lock() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("MOVE_LOCK_DUMP").expect("MOVE_LOCK_DUMP names the folder to write to"));
    let look = |cells: &[&str]| {
        let textures = Textures::default();
        let (session, id) = locked_session(cells);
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
        run_command(&mut w, "edit.select", json!({"ids": [id]}));
        w.rest();
        (w, textures)
    };
    let (mut w, textures) = look(&["LockMoveX", "LockMoveY"]);
    drag_with(&mut w, (4.0, 5.0), (5.5, 3.5), Modifiers::NONE);
    save_png(&dir.join("1-drag-of-a-shape-locked-both-ways.png"), paint(&w, &textures));
    let (mut w, textures) = look(&["LockMoveX"]);
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    let at = w.state().element("pane.size.x").expect("the X field is drawn").rect.center();
    click(&mut w, at);
    w.rest();
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "6.5");
    key(&mut w, Key::Enter, Modifiers::NONE);
    save_png(&dir.join("2-size-and-position-x-on-a-shape-locked-left-and-right.png"), paint(&w, &textures));
}
