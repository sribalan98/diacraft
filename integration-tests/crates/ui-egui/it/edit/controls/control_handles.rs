//! Control handles in the window: the control handles of the shape selected, hovered, taken hold of, dragged, let go and dropped with Escape, on the real window with
//! the pointer given to egui as a person's would be. The fixtures
//! are the Embellishments rows: Silt Chain's Length (observed), Pebble Sill's Depth (observed), Drift Knot's hidden Corner and the four frames' Thickness.
//! What is checked is what the window offers and the drawing the one command changed.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_frame;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, edit_window, key};
use crate::support::{Rest, Window, button, click, move_to, run_command};

const MM: f64 = 1.0 / 25.4;

/// A window on a new drawing whose page is in millimetres at 1:1 (the metric stencils' trials), at 100%.
fn metric_window() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    w.state_mut().execute("page.scale", &json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"})).unwrap();
    w.rest();
    w
}

fn drop(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let id = w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap() as u32;
    w.rest();
    id
}

fn select(w: &mut Window, id: u32) {
    w.state_mut().select(&[id]);
    w.rest();
}

/// Zooms to `percent` about the shape's middle, so that a small ornament is large on the screen.
fn zoom_on(w: &mut Window, id: u32, percent: f64) {
    let frame = shape_frame(w.state().session().document().unwrap(), 1, id).unwrap();
    let middle = at(w, frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
    run_command(w, "view.zoom", json!({"percent": percent, "x": middle.x, "y": middle.y}));
    w.rest();
}

/// The X of a control row of shape `id`, in inches, as the model holds it.
fn control_x(w: &mut Window, id: u32, row: &str) -> f64 {
    use diacraft_engine::doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let addr = CellAddr::in_row("Control", None, RowKey::name(row), "X");
    Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr).unwrap().value.cell.unwrap().value.as_ref().unwrap().number().unwrap()
}

fn height(w: &Window, id: u32) -> f64 {
    shape_frame(w.state().session().document().unwrap(), 1, id).unwrap().height
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn handle_point(w: &Window, id: u32) -> Pos2 {
    w.state().control_handle_point(id, 0).expect("the shape selected shows its control handle")
}

fn controls_state(w: &mut Window) -> Value {
    w.state().window_state()["controls"].clone()
}

/// Presses at `from`, moves by `by` (screen points) in steps and stops there with the button still down. → where the pointer is.
fn grab_and_move(w: &mut Window, from: Pos2, by: egui::Vec2) -> Pos2 {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=6 {
        move_to(w, from + by * (step as f32 / 6.0));
    }
    from + by
}

fn release(w: &mut Window, pos: Pos2) {
    button(w, pos, false);
    w.rest();
}

/// Screen points for a distance on the page in inches (y up on the page, down on the screen).
fn screen_by(w: &Window, (dx, dy): (f64, f64)) -> egui::Vec2 {
    let (a, b) = (at(w, 1.0, 1.0), at(w, 1.0 + dx, 1.0 + dy));
    b - a
}

#[test]
fn a_selected_ornament_shows_its_handle_and_hovering_it_offers_the_crosshair_and_its_tip() {
    let mut w = metric_window();
    let id = drop(&mut w, "embellishments.silt-chain", 4.0, 4.0);
    assert!(w.state().element("shape.control.0").is_none(), "nothing selected, no handle");
    select(&mut w, id);
    let element = w.state().element("shape.control.0").expect("the Length handle is offered");
    let handle = handle_point(&w, id);
    assert!(element.rect.contains(handle));
    let state = controls_state(&mut w);
    assert_eq!(state["shape"], id);
    assert_eq!(state["handles"][0]["row"], "Length");
    assert_eq!(state["handles"][0]["drag"], json!([true, false]), "XCon 2 drags along x, YCon 1 holds y");
    assert_eq!(state["handles"][0]["tip"], "Border length");
    for _ in 0..3 {
        move_to(&mut w, handle);
    }
    w.rest();
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Crosshair, "hovering the handle");
}

/// Through the pointer: the Length handle of a metric Silt Chain dragged by the trial's request (+0.213, +0.142) inches raises the outer height from 17.5 mm to about
/// 24.1 mm and moves H1 X, in one undo step; the other instance is untouched; undo puts the shape back.
#[test]
fn dragging_silt_chain_length_raises_its_height_in_one_undo_step() {
    let mut w = metric_window();
    let id = drop(&mut w, "embellishments.silt-chain", 4.0, 4.0);
    let other = drop(&mut w, "embellishments.silt-chain", 4.0, 6.5);
    select(&mut w, id);
    let (h0, x0, other0) = (height(&w, id), control_x(&mut w, id, "Length"), height(&w, other));
    assert!((h0 / MM - 17.5).abs() < 1e-6);
    let steps = undo_steps(&w);
    let by = screen_by(&w, (0.213, 0.142));
    let to = {
        let from = handle_point(&w, id);
        grab_and_move(&mut w, from, by)
    };
    let state = controls_state(&mut w);
    assert_eq!(state["dragging"]["index"], 0, "the drag is the handle's: {state}");
    release(&mut w, to);
    assert!((height(&w, id) / MM - 24.1).abs() < 0.3, "height {} mm", height(&w, id) / MM);
    assert!(control_x(&mut w, id, "Length") > x0);
    assert_eq!(height(&w, other), other0, "the other instance is untouched");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().selection(), [id], "the shape stays selected");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(height(&w, id), h0);
    assert_eq!(control_x(&mut w, id, "Length"), x0);
}

/// Through the pointer: Pebble Sill's Depth handle dragged a little right and up moves H1 X up from 1.0 mm along x only, in one undo step.
#[test]
fn dragging_pebble_sill_depth_moves_x_along_its_axis_in_one_undo_step() {
    let mut w = metric_window();
    let id = drop(&mut w, "embellishments.pebble-sill", 4.0, 4.0);
    select(&mut w, id);
    zoom_on(&mut w, id, 800.0);
    let x0 = control_x(&mut w, id, "Depth");
    assert!((x0 / MM - 1.0).abs() < 1e-6);
    let steps = undo_steps(&w);
    let by = screen_by(&w, (0.4 * MM, 0.27 * MM));
    let to = {
        let from = handle_point(&w, id);
        grab_and_move(&mut w, from, by)
    };
    release(&mut w, to);
    let x = control_x(&mut w, id, "Depth") / MM;
    assert!(x > 1.0 && (x - 1.4).abs() < 0.05, "X {x} mm");
    assert_eq!(undo_steps(&w), steps + 1);
}

/// The four frames' Thickness handles are offered and drag along x.
#[test]
fn the_four_frames_offer_their_thickness_handle_and_it_drags_along_x() {
    for master in ["embellishments.dune-keystone", "embellishments.vellum-turn", "embellishments.frost-panes", "embellishments.ink-comb"] {
        let mut w = metric_window();
        let id = drop(&mut w, master, 4.25, 5.5);
        select(&mut w, id);
        zoom_on(&mut w, id, 50.0);
        assert!(w.state().element("shape.control.0").is_some(), "{master}: the Thickness handle is offered");
        let x0 = control_x(&mut w, id, "Thickness");
        let by = screen_by(&w, (0.1, 0.05));
        let to = {
            let from = handle_point(&w, id);
            grab_and_move(&mut w, from, by)
        };
        release(&mut w, to);
        let moved = control_x(&mut w, id, "Thickness") - x0;
        assert!((moved - 0.1).abs() < 0.01, "{master}: X moved {moved} in");
    }
}

/// Drift Knot's Corner is hidden (YCon 6): the selection offers no handle, and a press where the row's place is (the middle of the bottom edge, where the south sizing
/// handle is) takes that handle or the shape, never the row: no `shape.move_control` is sent, and the row still keeps half the width.
#[test]
fn the_hidden_drift_knot_corner_offers_no_handle() {
    let mut w = metric_window();
    let id = drop(&mut w, "embellishments.drift-knot", 4.0, 4.0);
    select(&mut w, id);
    zoom_on(&mut w, id, 400.0);
    assert!(w.state().element("shape.control.0").is_none());
    assert_eq!(controls_state(&mut w), Value::Null);
    let corner = control_x(&mut w, id, "Corner");
    let frame = shape_frame(w.state().session().document().unwrap(), 1, id).unwrap();
    let place = at(&w, frame.x + corner, frame.y);
    let to = grab_and_move(&mut w, place, egui::vec2(20.0, 0.0));
    release(&mut w, to);
    let width = shape_frame(w.state().session().document().unwrap(), 1, id).unwrap().width;
    assert!((control_x(&mut w, id, "Corner") - width / 2.0).abs() < 1e-9, "the hidden row is not dragged: it is still half the width");
    let last = w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned);
    assert_ne!(last.as_deref(), Some("Modify Control"), "no handle's drag was sent");
}

/// Escape in the middle of a drag drops it: nothing is sent when the button comes up, and the drawing is as it was. A click on a handle sends nothing either.
#[test]
fn escape_drops_a_handle_drag_and_a_click_on_a_handle_changes_nothing() {
    let mut w = metric_window();
    let id = drop(&mut w, "embellishments.silt-chain", 4.0, 4.0);
    select(&mut w, id);
    let document = w.state().session().document().cloned();
    let (steps, revision) = (undo_steps(&w), w.state().session().revision());
    let to = {
        let from = handle_point(&w, id);
        grab_and_move(&mut w, from, egui::vec2(40.0, 10.0))
    };
    key(&mut w, Key::Escape, Modifiers::NONE);
    release(&mut w, to);
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(w.state().session().document().cloned(), document);
    let handle = handle_point(&w, id);
    click(&mut w, handle);
    w.rest();
    assert_eq!(undo_steps(&w), steps, "a click sends nothing");
    assert_eq!(w.state().session().document().cloned(), document);
}

/// Turns go through the shape's pose: Silt Chain turned a quarter to the left has its handle up the page from its corner, and a drag up the page moves Length X.
#[test]
fn a_turned_ornament_s_handle_is_where_the_turn_puts_it_and_drags_in_its_own_frame() {
    let mut w = metric_window();
    let id = drop(&mut w, "embellishments.silt-chain", 4.0, 5.0);
    w.state_mut().execute("shape.rotate", &json!({"ids": [id], "by": 90})).unwrap();
    select(&mut w, id);
    let corners = diacraft_engine::draw::shape_corners(w.state().session().document().unwrap(), 1, id).unwrap();
    let x0 = control_x(&mut w, id, "Length");
    let expected = at(&w, corners[0].0, corners[0].1 + x0);
    let handle = handle_point(&w, id);
    assert!((handle - expected).length() < 1.0, "{handle:?} against {expected:?}");
    let by = screen_by(&w, (0.0, 0.2));
    let to = grab_and_move(&mut w, handle, by);
    release(&mut w, to);
    assert!(control_x(&mut w, id, "Length") > x0 + 0.1, "a drag up the page is along the shape's x");
}

/// In the window: a member chosen by a second click shows its own handle, the group selected shows none of its members'.
#[test]
fn a_member_chosen_by_a_second_click_shows_its_own_handle() {
    let mut w = edit_window([1400.0, 900.0]);
    let a = drop(&mut w, "rectangle", 3.0, 4.0);
    let b = drop(&mut w, "rectangle", 6.0, 4.0);
    w.state_mut().execute("sheet.add_section", &json!({"id": a, "section": "Controls"})).unwrap();
    w.state_mut()
        .execute(
            "sheet.set_cells",
            &json!({"id": a, "writes": [{"cell": "Controls.Row_1.X", "formula": "Width*0.25"}, {"cell": "Controls.Row_1.Y", "formula": "Height*0.5"}]}),
        )
        .unwrap();
    let group = w.state_mut().execute("shape.group", &json!({"ids": [a, b]})).unwrap()["id"].as_u64().unwrap() as u32;
    w.rest();
    select(&mut w, group);
    assert!(w.state().element("shape.control.0").is_none(), "the group has no rows of its own");
    select(&mut w, a);
    assert!(w.state().control_handle_point(a, 0).is_some(), "the member's own handle");
    let x0 = control_x(&mut w, a, "Row_1");
    let to = {
        let (from, by) = (handle_point(&w, a), screen_by(&w, (0.25, 0.0)));
        grab_and_move(&mut w, from, by)
    };
    release(&mut w, to);
    assert!((control_x(&mut w, a, "Row_1") - x0 - 0.25).abs() < 0.01);
}

/// A control handle drawn where the rotation handle is does not take its press (`controls.rs`: the rotation handle keeps its own): the pointer there is the rotation's, and
/// the drag turns the shape and leaves the row.
#[test]
fn the_rotation_handle_keeps_its_press_from_a_control_handle_over_it() {
    let mut w = edit_window([1400.0, 900.0]);
    let id = drop(&mut w, "rectangle", 4.0, 4.0);
    w.state_mut().execute("sheet.add_section", &json!({"id": id, "section": "Controls"})).unwrap();
    // The rotation handle is 36 points above the middle of the top side, which at 100% is 0.375 inch.
    let writes = json!([{"cell": "Controls.Row_1.X", "formula": "Width*0.5"}, {"cell": "Controls.Row_1.Y", "formula": "Height+0.375 in"}]);
    w.state_mut().execute("sheet.set_cells", &json!({"id": id, "writes": writes})).unwrap();
    w.rest();
    select(&mut w, id);
    let frame = shape_frame(w.state().session().document().unwrap(), 1, id).unwrap();
    let rotation = at(&w, frame.x + frame.width / 2.0, frame.y + frame.height + 0.375);
    assert!((handle_point(&w, id) - rotation).length() < 1.0, "the fixture puts the control handle on the rotation handle");
    for _ in 0..3 {
        move_to(&mut w, rotation);
    }
    w.rest();
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Grab, "the pointer is the rotation handle's");
    let x0 = control_x(&mut w, id, "Row_1");
    let to = grab_and_move(&mut w, rotation, egui::vec2(60.0, 20.0));
    release(&mut w, to);
    let turned = shape_frame(w.state().session().document().unwrap(), 1, id).unwrap();
    assert!((turned.angle - frame.angle).abs() > 0.1, "the drag turned the shape: {} to {}", frame.angle, turned.angle);
    assert_eq!(control_x(&mut w, id, "Row_1"), x0, "and left the row");
}

/// Pictures of the handles on two fixtures, written to the folder `CONTROL_HANDLE_DUMP` names, for a person to look at: Silt Chain and a frame, selected, in each theme,
/// and Silt Chain in the middle of a drag. Not a test of anything.
#[test]
#[ignore = "writes pictures of the control handles to CONTROL_HANDLE_DUMP, for a person to look at"]
fn a_look_at_the_handles() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("CONTROL_HANDLE_DUMP").expect("CONTROL_HANDLE_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        for (master, x, y, percent) in [("embellishments.silt-chain", 4.0, 5.0, 150.0), ("embellishments.ink-comb", 4.25, 5.5, 50.0)] {
            let textures = Textures::default();
            let mut session = Session::new();
            session.execute("file.new", &json!({})).unwrap();
            let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
            let mut w = egui_kittest::Harness::builder()
                .with_size([1200.0, 800.0])
                .with_pixels_per_point(1.0)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| {
                    app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
                });
            w.rest();
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            w.state_mut().execute("page.scale", &json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"})).unwrap();
            let id = drop(&mut w, master, x, y);
            select(&mut w, id);
            zoom_on(&mut w, id, percent);
            let name = master.trim_start_matches("embellishments.");
            save_png(&dir.join(format!("{theme}-{name}-selected.png")), paint(&w, &textures));
            if name == "silt-chain" {
                let by = screen_by(&w, (0.3, 0.1));
                {
                    let from = handle_point(&w, id);
                    grab_and_move(&mut w, from, by)
                };
                save_png(&dir.join(format!("{theme}-{name}-dragging.png")), paint(&w, &textures));
            }
        }
    }
}
