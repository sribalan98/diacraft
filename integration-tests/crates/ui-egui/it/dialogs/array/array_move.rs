//! Array Shapes and Move Shapes in the window: the two entries at the end of Home > Arrange > Position and under View > Macros > Add-Ons > Extras, and their dialogs.
//! The pointer and the keys are given to egui as a person's would be; what is checked is the drawing the commands changed
//! and what the window drew.

use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, press, run_command};

const TOL: f64 = 1.0e-5;

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

/// Types `text` into the box `name`, over what it held.
fn type_into(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// The pins of the shapes of page 1 in the order of the drawing.
fn pins(w: &Window) -> Vec<(u32, f64, f64)> {
    let doc = w.state().session().document().unwrap();
    let ids: Vec<u32> = doc.page(1).unwrap().shapes.iter().map(|s| s.id).collect();
    let resolver = diacraft_doc::Resolver::new(doc);
    let number = |id: u32, cell: &str| {
        let at = diacraft_doc::SheetRef::Shape(doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap());
        resolver
            .resolve(&at, &diacraft_doc::CellAddr::direct(cell))
            .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
            .unwrap()
    };
    ids.into_iter().map(|id| (id, number(id, "PinX"), number(id, "PinY"))).collect()
}

fn positions(w: &Window) -> Vec<(f64, f64)> {
    pins(w).into_iter().map(|(_, x, y)| (x, y)).collect()
}

fn near_all(got: &[(f64, f64)], want: &[(f64, f64)]) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g.0 - w.0).abs() < TOL && (g.1 - w.1).abs() < TOL, "{got:?}, want {want:?}");
    }
}

fn selection(w: &Window) -> Vec<u32> {
    w.state().window_state()["selection"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect()
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({ "ids": ids }));
    w.rest();
}

/// A window on the Home tab with one rectangle 1 by 0.5 in at (2, 2), selected.
fn window_with_one() -> (Window, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    let id =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap()["id"].as_u64().unwrap() as u32;
    w.state_mut().execute("shape.resize", &json!({"id": id, "x": 1.5, "y": 1.75, "width": 1.0, "height": 0.5})).unwrap();
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    select(&mut w, &[id]);
    (w, id)
}

fn array_dialog(w: &Window) -> Value {
    w.state().window_state()["arrayDialog"].clone()
}

fn move_dialog(w: &Window) -> Value {
    w.state().window_state()["moveDialog"].clone()
}

fn open(w: &mut Window, command: &str) {
    run_command(w, command, json!({}));
    w.rest();
}

// ---- where the two entries stand ------------------------------------------------------------------------------------------------------

#[test]
fn position_ends_with_the_two_entries_after_a_separator_and_they_open_the_dialogs() {
    let (mut w, _) = window_with_one();
    press(&mut w, "ribbon.Home.PositionMenu");
    w.rest();
    let top = |w: &Window, name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.top();
    assert!(top(&w, "menu.RotateDiagram") < top(&w, "menu.PositionExtrasLine"));
    assert!(top(&w, "menu.PositionExtrasLine") < top(&w, "menu.ArrayShapes") && top(&w, "menu.ArrayShapes") < top(&w, "menu.MoveShapes"));
    assert!(enabled(&w, "menu.ArrayShapes") && enabled(&w, "menu.MoveShapes"));
    press(&mut w, "menu.ArrayShapes");
    w.rest();
    assert!(!array_dialog(&w).is_null(), "Array Shapes is open");
    run_command(&mut w, "arrange.array_shapes", json!({"close": true}));
    assert!(array_dialog(&w).is_null());
    press(&mut w, "ribbon.Home.PositionMenu");
    w.rest();
    press(&mut w, "menu.MoveShapes");
    w.rest();
    assert!(!move_dialog(&w).is_null(), "Move Shapes is open");
}

#[test]
fn add_ons_extras_holds_the_same_two_entries() {
    let (mut w, _) = window_with_one();
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    w.rest();
    press(&mut w, "ribbon.View.AddOnsMenu");
    w.rest();
    press(&mut w, "menu.AddOnsExtras");
    w.rest();
    assert!(enabled(&w, "menu.ArrayShapes") && enabled(&w, "menu.MoveShapes"));
    press(&mut w, "menu.MoveShapes");
    w.rest();
    assert!(!move_dialog(&w).is_null(), "Move Shapes is open");
}

#[test]
fn both_entries_and_add_ons_are_greyed_with_nothing_selected() {
    let (mut w, _) = window_with_one();
    select(&mut w, &[]);
    for command in ["arrange.array_shapes", "arrange.move_shapes"] {
        let why = w.state().command_enabled(command).expect_err("greyed with nothing selected");
        assert!(why.contains("nothing is selected"), "{command}: {why}");
        assert!(w.state_mut().execute(command, &json!({})).is_err(), "{command} opens nothing");
    }
    press(&mut w, "ribbon.Home.PositionMenu");
    w.rest();
    assert!(!enabled(&w, "menu.ArrayShapes") && !enabled(&w, "menu.MoveShapes"));
    press(&mut w, "ribbon.Home.PositionMenu");
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    w.rest();
    assert!(!enabled(&w, "ribbon.View.AddOnsMenu"));
}

// ---- Array Shapes ----------------------------------------------------------------------------------------------------------------------

/// The read: Between shape centers, 2 rows at 0.5 in, 3 columns at 1 in and the box clear. OK makes the array in one step, "Arraying Selection", and selects the copies alone.
#[test]
fn array_shapes_opens_with_the_read_values_and_ok_makes_the_array() {
    let (mut w, a) = window_with_one();
    open(&mut w, "arrange.array_shapes");
    let d = array_dialog(&w);
    assert_eq!(
        (
            d["rows"].as_str(),
            d["columns"].as_str(),
            d["row_spacing"].as_str(),
            d["column_spacing"].as_str(),
            d["between"].as_str(),
            d["match_rotation"].as_bool()
        ),
        (Some("2"), Some("3"), Some("0.5 in"), Some("1 in"), Some("centers"), Some(false)),
        "{d}"
    );
    let before = undo_steps(&w);
    click_on(&mut w, "array.ok");
    assert!(array_dialog(&w).is_null(), "{}", array_dialog(&w));
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (before + 1, Some("Arraying Selection")));
    near_all(&positions(&w), &[(2.0, 2.0), (3.0, 2.0), (4.0, 2.0), (2.0, 2.5), (3.0, 2.5), (4.0, 2.5)]);
    let all: Vec<u32> = pins(&w).iter().map(|(id, ..)| *id).collect();
    assert_eq!(all[0], a);
    let mut selected = selection(&w);
    selected.sort_unstable();
    assert_eq!(selected, all[1..], "the copies alone are selected, the original not");
}

/// What is typed and the other choice of spacing reach the command: three rows going down and two columns, between edges.
#[test]
fn array_shapes_sends_what_is_typed() {
    let (mut w, _) = window_with_one();
    open(&mut w, "arrange.array_shapes");
    type_into(&mut w, "array.rows", "3");
    type_into(&mut w, "array.columns", "2");
    type_into(&mut w, "array.column_spacing", "1.5");
    type_into(&mut w, "array.row_spacing", "-0.5");
    click_on(&mut w, "array.edges");
    assert_eq!(array_dialog(&w)["between"], json!("edges"));
    click_on(&mut w, "array.ok");
    near_all(&positions(&w), &[(2.0, 2.0), (4.5, 2.0), (2.0, 1.0), (4.5, 1.0), (2.0, 0.0), (4.5, 0.0)]);
}

/// Match primary shape's rotation is sent: a shape turned a quarter gets its columns up the page.
#[test]
fn match_rotation_is_sent() {
    let (mut w, a) = window_with_one();
    w.state_mut().execute("shape.rotate", &json!({"ids": [a], "angle": 90})).unwrap();
    w.rest();
    open(&mut w, "arrange.array_shapes");
    type_into(&mut w, "array.rows", "1");
    type_into(&mut w, "array.columns", "2");
    type_into(&mut w, "array.column_spacing", "2");
    click_on(&mut w, "array.rotation");
    click_on(&mut w, "array.ok");
    near_all(&positions(&w), &[(2.0, 2.0), (2.0, 4.0)]);
}

/// A refusal is said in the dialog, which stays, and nothing changes; Cancel and Escape close without a step.
#[test]
fn a_refused_array_stays_in_the_dialog_and_cancel_changes_nothing() {
    let (mut w, _) = window_with_one();
    open(&mut w, "arrange.array_shapes");
    type_into(&mut w, "array.column_spacing", "0");
    let before = undo_steps(&w);
    click_on(&mut w, "array.ok");
    let said = array_dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("on top of each other"), "{said}");
    assert!(w.state().element("array.error").is_some());
    type_into(&mut w, "array.columns", "two");
    click_on(&mut w, "array.ok");
    let said = array_dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.starts_with("Columns, Number: "), "{said}");
    assert_eq!(undo_steps(&w), before);
    click_on(&mut w, "array.cancel");
    assert!(array_dialog(&w).is_null());
    open(&mut w, "arrange.array_shapes");
    assert_eq!(array_dialog(&w)["columns"], json!("3"), "it keeps nothing");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(array_dialog(&w).is_null());
    assert_eq!((undo_steps(&w), positions(&w).len()), (before, 1));
}

/// A metric page opens the spacings at 10 mm and 25 mm, and on a plan the lengths typed are the drawing's.
#[test]
fn the_spacings_are_10_mm_on_a_metric_page_and_the_lengths_are_the_drawings() {
    let (mut w, _) = window_with_one();
    w.state_mut().execute("page.units", &json!({"units": "mm"})).unwrap();
    open(&mut w, "arrange.array_shapes");
    let d = array_dialog(&w);
    assert_eq!((d["row_spacing"].as_str(), d["column_spacing"].as_str()), (Some("10 mm"), Some("25 mm")), "{d}");
    run_command(&mut w, "arrange.array_shapes", json!({"close": true}));
    w.state_mut().execute("page.units", &json!({"units": "IN"})).unwrap();
    // A plan where 12 inches of the drawing are one of paper: the shape drawn before is 12 times as large in the drawing.
    w.state_mut().execute("page.scale", &json!({"paper": 1, "paper_unit": "in", "drawing": 12, "drawing_unit": "in"})).unwrap();
    w.rest();
    let was = positions(&w);
    open(&mut w, "arrange.array_shapes");
    type_into(&mut w, "array.rows", "1");
    type_into(&mut w, "array.columns", "2");
    type_into(&mut w, "array.column_spacing", "60");
    click_on(&mut w, "array.ok");
    let now = positions(&w);
    assert!((now[1].0 - was[0].0 - 60.0).abs() < TOL, "60 inches of the drawing apart: {was:?} {now:?}");
}

/// The dialog holds Apply, OK and Cancel beside Help (`help_map::` covers Help), and Enter is OK while no box has the keyboard.
#[test]
fn the_dialog_has_apply_ok_and_cancel_and_enter_is_ok() {
    let (mut w, _) = window_with_one();
    open(&mut w, "arrange.array_shapes");
    for name in ["array.apply", "array.ok", "array.cancel"] {
        assert!(enabled(&w, name), "{name}");
    }
    let before = undo_steps(&w);
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(array_dialog(&w).is_null());
    assert_eq!((undo_steps(&w), positions(&w).len()), (before + 1, 6));
}

/// Apply makes the array with the dialog still open and selects the copies; OK after it with nothing changed only closes, and Cancel after it takes nothing back.
#[test]
fn apply_makes_the_array_with_the_dialog_open_and_ok_after_it_only_closes() {
    let (mut w, _) = window_with_one();
    let before = undo_steps(&w);
    open(&mut w, "arrange.array_shapes");
    type_into(&mut w, "array.rows", "1");
    assert_eq!(array_dialog(&w)["applied"], json!(false));
    click_on(&mut w, "array.apply");
    assert!(!array_dialog(&w).is_null(), "Apply leaves the dialog open");
    assert_eq!(array_dialog(&w)["applied"], json!(true));
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (before + 1, Some("Arraying Selection")));
    near_all(&positions(&w), &[(2.0, 2.0), (3.0, 2.0), (4.0, 2.0)]);
    let all: Vec<u32> = pins(&w).iter().map(|(id, ..)| *id).collect();
    let mut selected = selection(&w);
    selected.sort_unstable();
    assert_eq!(selected, all[1..], "the copies alone are selected");
    click_on(&mut w, "array.ok");
    assert!(array_dialog(&w).is_null());
    assert_eq!((undo_steps(&w), positions(&w).len()), (before + 1, 3), "OK after an Apply with nothing changed only closes");
}

/// A change after an Apply makes OK run the command again, on the shapes selected then; Cancel after an Apply closes and takes nothing back.
#[test]
fn ok_after_a_change_makes_another_array_and_cancel_takes_nothing_back() {
    let (mut w, _) = window_with_one();
    let before = undo_steps(&w);
    open(&mut w, "arrange.array_shapes");
    type_into(&mut w, "array.rows", "1");
    click_on(&mut w, "array.apply");
    type_into(&mut w, "array.columns", "2");
    assert_eq!(array_dialog(&w)["applied"], json!(true), "Apply made the first array");
    click_on(&mut w, "array.ok");
    assert!(array_dialog(&w).is_null());
    assert_eq!((undo_steps(&w), positions(&w).len()), (before + 2, 5), "the two copies were arrayed once more");

    let (mut w, _) = window_with_one();
    let before = undo_steps(&w);
    open(&mut w, "arrange.array_shapes");
    click_on(&mut w, "array.apply");
    click_on(&mut w, "array.cancel");
    assert!(array_dialog(&w).is_null());
    assert_eq!((undo_steps(&w), positions(&w).len()), (before + 1, 6), "Cancel takes nothing back");
}

/// A refusal on Apply is said in the dialog, which stays, with nothing made.
#[test]
fn a_refused_apply_stays_in_the_dialog() {
    let (mut w, _) = window_with_one();
    let before = undo_steps(&w);
    open(&mut w, "arrange.array_shapes");
    type_into(&mut w, "array.column_spacing", "0");
    click_on(&mut w, "array.apply");
    let said = array_dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("on top of each other"), "{said}");
    assert_eq!((array_dialog(&w)["applied"].clone(), undo_steps(&w)), (json!(false), before));
}

// ---- Move Shapes -----------------------------------------------------------------------------------------------------------------------

/// The read: it opens on Horizontal/Vertical with 1 in across and 0.5 in up, the same offset as 1.11803 in at 26.56505 deg, and Duplicate clear.
#[test]
fn move_shapes_opens_with_an_inch_across_and_half_an_inch_up() {
    let (mut w, _) = window_with_one();
    open(&mut w, "arrange.move_shapes");
    let d = move_dialog(&w);
    assert_eq!(
        (d["mode"].as_str(), d["x"].as_str(), d["y"].as_str(), d["distance"].as_str(), d["angle"].as_str(), d["duplicate"].as_bool()),
        (Some("horizontal_vertical"), Some("1 in"), Some("0.5 in"), Some("1.11803 in"), Some("26.56505 deg"), Some(false)),
        "{d}"
    );
}

/// A metric page offers 25 mm across and 12.5 mm up, and the same offset as a distance and an angle.
#[test]
fn a_metric_page_offers_25_mm_and_12_5_mm() {
    let (mut w, _) = window_with_one();
    w.state_mut().execute("page.units", &json!({"units": "mm"})).unwrap();
    open(&mut w, "arrange.move_shapes");
    let d = move_dialog(&w);
    assert_eq!(
        (d["x"].as_str(), d["y"].as_str(), d["distance"].as_str(), d["angle"].as_str()),
        (Some("25 mm"), Some("12.5 mm"), Some("27.95085 mm"), Some("26.56505 deg")),
        "{d}"
    );
}

/// The offer is made again each time, and the Direction chosen is kept: Distance/Angle stays chosen with the boxes holding the offered values, not what was typed.
#[test]
fn the_direction_chosen_is_kept_and_the_boxes_are_offered_afresh() {
    let (mut w, _) = window_with_one();
    open(&mut w, "arrange.move_shapes");
    click_on(&mut w, "move.mode.polar");
    type_into(&mut w, "move.distance", "2");
    type_into(&mut w, "move.angle", "30");
    click_on(&mut w, "move.ok");
    near_all(&positions(&w), &[(3.732_051, 3.0)]);
    open(&mut w, "arrange.move_shapes");
    let d = move_dialog(&w);
    assert_eq!(
        (d["mode"].as_str(), d["distance"].as_str(), d["angle"].as_str(), d["x"].as_str(), d["y"].as_str(), d["duplicate"].as_bool()),
        (Some("distance_angle"), Some("1.11803 in"), Some("26.56505 deg"), Some("1 in"), Some("0.5 in"), Some(false)),
        "{d}"
    );
    click_on(&mut w, "move.mode.xy");
    click_on(&mut w, "move.cancel");
    open(&mut w, "arrange.move_shapes");
    assert_eq!(move_dialog(&w)["mode"], json!("horizontal_vertical"), "the choice made last is kept");
}

/// Horizontal 1 and vertical 0, Apply, OK: at (3, 2) and one step "Moving Selection". The same, Apply, horizontal 2, OK: (5, 2) and two steps. Opened again, the offer is back.
#[test]
fn v55_apply_then_ok() {
    let (mut w, _) = window_with_one();
    let before = undo_steps(&w);
    open(&mut w, "arrange.move_shapes");
    type_into(&mut w, "move.x", "1");
    type_into(&mut w, "move.y", "0");
    click_on(&mut w, "move.apply");
    near_all(&positions(&w), &[(3.0, 2.0)]);
    assert!(!move_dialog(&w).is_null(), "Apply leaves the dialog open");
    click_on(&mut w, "move.ok");
    assert!(move_dialog(&w).is_null());
    near_all(&positions(&w), &[(3.0, 2.0)]);
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (before + 1, Some("Moving Selection")));

    let (mut w, _) = window_with_one();
    let before = undo_steps(&w);
    open(&mut w, "arrange.move_shapes");
    type_into(&mut w, "move.x", "1");
    type_into(&mut w, "move.y", "0");
    click_on(&mut w, "move.apply");
    type_into(&mut w, "move.x", "2");
    click_on(&mut w, "move.ok");
    near_all(&positions(&w), &[(5.0, 2.0)]);
    assert_eq!(undo_steps(&w), before + 2);
    open(&mut w, "arrange.move_shapes");
    assert_eq!((move_dialog(&w)["x"].clone(), move_dialog(&w)["y"].clone()), (json!("1 in"), json!("0.5 in")));
}

/// OK with the boxes as the dialog offered them moves the shape 1 in across and 0.5 in up.
#[test]
fn ok_on_the_offer_moves_by_the_offer() {
    let (mut w, _) = window_with_one();
    open(&mut w, "arrange.move_shapes");
    click_on(&mut w, "move.ok");
    near_all(&positions(&w), &[(3.0, 2.5)]);
}

#[test]
fn distance_and_angle_move_the_selection() {
    let (mut w, _) = window_with_one();
    open(&mut w, "arrange.move_shapes");
    click_on(&mut w, "move.mode.polar");
    type_into(&mut w, "move.distance", "2");
    type_into(&mut w, "move.angle", "30");
    click_on(&mut w, "move.ok");
    near_all(&positions(&w), &[(3.732_051, 3.0)]);
}

/// Duplicate leaves the original in place and selected, the copy is not selected, and Cancel takes nothing back.
#[test]
fn duplicate_leaves_the_original_selected_and_cancel_takes_nothing_back() {
    let (mut w, a) = window_with_one();
    let before = undo_steps(&w);
    open(&mut w, "arrange.move_shapes");
    type_into(&mut w, "move.x", "0");
    type_into(&mut w, "move.y", "1");
    click_on(&mut w, "move.duplicate");
    click_on(&mut w, "move.apply");
    near_all(&positions(&w), &[(2.0, 2.0), (2.0, 3.0)]);
    let copy = pins(&w)[1].0;
    assert_ne!(copy, a);
    assert_eq!(selection(&w), vec![a], "the original stays selected, the copy is not");
    assert_eq!((undo_steps(&w), undo_label(&w).as_deref()), (before + 1, Some("Moving Selection")));
    click_on(&mut w, "move.cancel");
    assert!(move_dialog(&w).is_null());
    assert_eq!(positions(&w).len(), 2, "Cancel takes nothing back");
}

/// Without Duplicate the shape moved stays selected.
#[test]
fn the_shape_moved_stays_selected() {
    let (mut w, a) = window_with_one();
    open(&mut w, "arrange.move_shapes");
    click_on(&mut w, "move.ok");
    assert_eq!(selection(&w), vec![a]);
}

/// A refusal is said in the dialog, which stays: a duplicate at no distance would hide the original. A move of nothing closes and makes no step.
#[test]
fn a_refused_move_stays_in_the_dialog_and_a_move_of_nothing_makes_no_step() {
    let (mut w, _) = window_with_one();
    let before = undo_steps(&w);
    open(&mut w, "arrange.move_shapes");
    type_into(&mut w, "move.x", "0");
    type_into(&mut w, "move.y", "0");
    click_on(&mut w, "move.duplicate");
    click_on(&mut w, "move.ok");
    let said = move_dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("hide the original"), "{said}");
    click_on(&mut w, "move.duplicate");
    click_on(&mut w, "move.ok");
    assert!(move_dialog(&w).is_null());
    assert_eq!(undo_steps(&w), before);
}

/// Pictures of the two dialogs and of a page before and after each, written to the folder `ARRAY_MOVE_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of Array Shapes and Move Shapes to ARRAY_MOVE_SHOTS, for a person to look at"]
fn a_look_at_array_and_move() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("ARRAY_MOVE_SHOTS").expect("ARRAY_MOVE_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 75}));
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    let drop = |w: &mut Window, x: f64, y: f64| {
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap() as u32
    };
    let a = drop(&mut w, 2.0, 2.0);
    let b = drop(&mut w, 4.0, 2.0);
    let wire = w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap()["id"].as_u64().unwrap() as u32;
    select(&mut w, &[a, b, wire]);
    let shot = |w: &Window, what: &str| save_png(&dir.join(format!("{what}.png")), paint(w, &textures));
    shot(&w, "1-array-before");
    open(&mut w, "arrange.array_shapes");
    shot(&w, "2-array-dialog");
    type_into(&mut w, "array.columns", "3");
    type_into(&mut w, "array.rows", "3");
    click_on(&mut w, "array.ok");
    w.rest();
    shot(&w, "3-array-after");
    run_command(&mut w, "edit.undo", json!({}));
    select(&mut w, &[a, b, wire]);
    shot(&w, "4-move-before");
    open(&mut w, "arrange.move_shapes");
    shot(&w, "5-move-dialog");
    click_on(&mut w, "move.mode.polar");
    type_into(&mut w, "move.distance", "3");
    type_into(&mut w, "move.angle", "45");
    click_on(&mut w, "move.duplicate");
    click_on(&mut w, "move.apply");
    shot(&w, "6-move-dialog-applied");
    click_on(&mut w, "move.ok");
    w.rest();
    shot(&w, "7-move-after");
    press(&mut w, "ribbon.Home.PositionMenu");
    w.rest();
    shot(&w, "8-position-menu");
    press(&mut w, "ribbon.Home.PositionMenu");
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    w.rest();
    press(&mut w, "ribbon.View.AddOnsMenu");
    w.rest();
    press(&mut w, "menu.AddOnsExtras");
    w.rest();
    shot(&w, "9-add-ons-extras");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The shapes of an array are the ones selected on the page on view: a program that shows another page while the dialog is open does not have OK copy the shape of the page before
/// that has the same number.
#[test]
fn array_shapes_takes_no_shape_of_the_page_it_opened_on_for_a_selection_of_another() {
    let (mut w, id) = window_with_one();
    run_command(&mut w, "page.add", json!({}));
    let second = w.state().session().document().unwrap().pages.get(1).unwrap().id;
    let other = w.state_mut().execute("shape.drop", &json!({"master": "ellipse", "page": second, "x": 6.0, "y": 4.0})).unwrap()["id"].clone();
    assert_eq!(other, json!(id), "the two shapes have the same number, each on its page");
    run_command(&mut w, "page.select", json!({"id": 1}));
    select(&mut w, &[id]);
    open(&mut w, "arrange.array_shapes");
    run_command(&mut w, "page.select", json!({"id": second}));
    select(&mut w, &[id]);
    if w.state().element("array.ok").is_some() {
        click_on(&mut w, "array.ok");
    }
    assert_eq!(pins(&w).len(), 1, "the array was made on the page the dialog opened on, of a selection made on another: {}", array_dialog(&w));
}
