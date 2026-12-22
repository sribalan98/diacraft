//! Page Setup's Page Properties tab has a live **Measurement units** list of the twenty. A choice
//! sends `page.units` on OK: the rulers and Size & Position count in the units chosen, the drawing scale is unchanged, and it is one undo step. Cancel sends nothing. A new
//! US drawing measures in fractional inches, so the box opens on Inches.

use diacraft_ui_egui::canvas::page_drawing::page_settings;
use diacraft_units::Unit;
use egui::{Key, Modifiers, accesskit::Role};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window, frame_of, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, elements_named, press, run_command};

/// The list, in its order.
const LIST: [&str; 20] = [
    "Inches",
    "Feet and Inches",
    "Yards",
    "Miles",
    "Inches (decimal)",
    "Feet (decimal)",
    "Miles (decimal)",
    "Millimeters",
    "Centimeters",
    "Meters",
    "Kilometers",
    "Picas",
    "Points",
    "Ciceros",
    "Didots",
    "Weeks",
    "Days",
    "Hours",
    "Minutes",
    "Seconds",
];

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// What the Measurement units box shows, as assistive technology reads it.
fn units_box(w: &Window) -> Option<String> {
    w.get_by_role_and_label(Role::ComboBox, "Measurement units").value()
}

/// `page.setup` of page `page`.
fn setup(w: &mut Window, page: u32) -> Value {
    w.state_mut().execute("page.setup", &json!({ "page": page })).unwrap()
}

/// The unit the rulers of page `page` count in, as the window reads the page.
fn ruler_unit(w: &Window, page: u32) -> Unit {
    page_settings(w.state().session().document().unwrap(), page).unwrap().ruler_unit
}

fn open_properties(w: &mut Window) {
    run_command(w, "window.pageSetup", json!({"tab": "Page Properties"}));
    assert_eq!(w.state().window_state()["pageSetup"], "Page Properties");
}

/// Opens the Measurement units list and takes `item` from it, as a person does.
fn choose_units(w: &mut Window, item: &str) {
    press(w, "pagesetup.units");
    w.rest();
    let name = format!("pagesetup.units.{item}");
    assert!(w.state().element(&name).is_some(), "{item} is not in the open list: {:?}", elements_named(w, "pagesetup.units."));
    press(w, &name);
    w.rest();
}

fn ok(w: &mut Window) {
    press(w, "pagesetup.ok");
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null, "OK closes the dialog: {:?}", w.state().window_state()["pageSetupError"]);
}

/// Types `text` in the pane field `name` and ends it with Enter.
fn type_in(w: &mut Window, name: &str, text: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
    key(w, Key::A, ctrl());
    type_text(w, text);
    key(w, Key::Enter, Modifiers::NONE);
}

fn shown_in(w: &Window, name: &str) -> String {
    w.state().pane_field_text(name).unwrap_or_else(|| panic!("{name} was not drawn")).to_owned()
}

/// A rectangle dropped at (4, 5), 1.5 by 1 inches and selected, with Size & Position open.
fn window_with_a_shape() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    (w, id)
}

// ---------------------------------------------------------------------------------------------------------------- the list

/// The box is live and lists the twenty, top to bottom in the order, every row in the window; a new drawing's page is in decimal inches.
#[test]
fn the_measurement_units_box_is_live_and_lists_the_twenty_in_order() {
    let (mut w, _) = window_with_a_shape();
    open_properties(&mut w);
    assert!(is_enabled(&w, "pagesetup.units"), "the box is live");
    assert_eq!(units_box(&w).as_deref(), Some("Inches"), "a new US drawing is in fractional inches");
    assert_eq!(w.state().window_state()["pageSetupDraft"]["units"], "Inches");
    press(&mut w, "pagesetup.units");
    w.rest();
    let mut rows = elements_named(&w, "pagesetup.units.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let names: Vec<&str> = rows.iter().map(|(n, _, _)| n.trim_start_matches("pagesetup.units.")).collect();
    assert_eq!(names, LIST, "the twenty, in order");
    let screen = w.ctx.content_rect();
    for (name, rect, enabled) in &rows {
        assert!(*enabled, "{name} can be chosen");
        assert!(screen.contains_rect(*rect), "{name} is in the window, not behind a scroll: {rect:?}");
    }
    // A person reads them too.
    for item in LIST {
        assert!(!w.get_all_by_label(item).collect::<Vec<_>>().is_empty(), "{item} is read out");
    }
    // The last row is clicked where it is drawn, with no scroll: a row hidden by a scroll would take no click there.
    press(&mut w, "pagesetup.units.Seconds");
    w.rest();
    assert_eq!(units_box(&w).as_deref(), Some("Seconds"), "the last row is in view and takes the click");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---------------------------------------------------------------------------------------------------------------- a choice

/// A choice and OK: one `page.units`, one undo step; the rulers and Size & Position count in the units chosen, and the drawing scale is unchanged. Undo puts the inches back.
#[test]
fn a_choice_changes_the_rulers_and_size_and_position_not_the_scale_in_one_undo_step() {
    let (mut w, id) = window_with_a_shape();
    let page = page_id(&w);
    let before = setup(&mut w, page);
    assert_eq!(shown_in(&w, "pane.size.width"), "1.5 in");
    assert_eq!(ruler_unit(&w, page), Unit::InchFine, "a new drawing's rulers count in fractional inches");
    let steps = undo_steps(&w);
    open_properties(&mut w);
    choose_units(&mut w, "Millimeters");
    assert_eq!(units_box(&w).as_deref(), Some("Millimeters"), "the box shows the choice");
    assert_eq!(undo_steps(&w), steps, "nothing is sent before OK");
    ok(&mut w);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let after = setup(&mut w, page);
    assert_eq!(after["units"]["code"], "MM");
    assert_eq!(after["drawing"], before["drawing"], "the drawing scale and the page's drawing size are unchanged");
    assert_eq!(after["scale"]["preset"], before["scale"]["preset"]);
    assert!(near(frame_of(&w, id).2, 1.5), "the shape is as it was");
    assert_eq!(ruler_unit(&w, page), Unit::Millimetre, "the rulers count in millimetres");
    w.rest();
    assert_eq!(shown_in(&w, "pane.size.width"), "38.1 mm", "Size & Position shows millimetres");
    assert_eq!(shown_in(&w, "pane.size.x"), "101.6 mm");
    // A number typed is in millimetres now.
    type_in(&mut w, "pane.size.width", "50.8");
    assert!(near(frame_of(&w, id).2, 2.0), "50.8 mm are 2 inches: {:?}", frame_of(&w, id));
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w, page)["units"]["code"], "IN_F", "undo puts the inches back");
    assert_eq!(ruler_unit(&w, page), Unit::InchFine);
    w.rest();
    assert_eq!(shown_in(&w, "pane.size.width"), "1.5 in");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Feet and Inches and the units of time show and take lengths as say (a plain number is feet, or the unit of time; a day is a drawing inch).
#[test]
fn feet_and_inches_and_the_units_of_time_show_and_take_lengths() {
    let (mut w, id) = window_with_a_shape();
    let page = page_id(&w);
    open_properties(&mut w);
    choose_units(&mut w, "Feet and Inches");
    ok(&mut w);
    assert_eq!(ruler_unit(&w, page), Unit::FeetInches);
    assert_eq!(shown_in(&w, "pane.size.width"), "0 ft. 1.5 in.");
    type_in(&mut w, "pane.size.width", "1");
    assert!(near(frame_of(&w, id).2, 12.0), "a plain number is feet: {:?}", frame_of(&w, id));
    assert_eq!(shown_in(&w, "pane.size.width"), "1 ft. 0 in.");
    open_properties(&mut w);
    assert_eq!(units_box(&w).as_deref(), Some("Feet and Inches"), "the box opens on the page's units");
    choose_units(&mut w, "Weeks");
    ok(&mut w);
    assert_eq!(ruler_unit(&w, page), Unit::ElapsedWeek);
    assert_eq!(shown_in(&w, "pane.size.width"), "1.7143 ew.", "twelve drawing inches are twelve days");
    type_in(&mut w, "pane.size.width", "2");
    assert!(near(frame_of(&w, id).2, 14.0), "two weeks are fourteen drawing inches: {:?}", frame_of(&w, id));
    type_in(&mut w, "pane.size.width", "3 days");
    assert!(near(frame_of(&w, id).2, 3.0));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Cancel and Esc send nothing.
#[test]
fn cancel_and_escape_send_nothing() {
    let (mut w, _) = window_with_a_shape();
    let page = page_id(&w);
    let steps = undo_steps(&w);
    open_properties(&mut w);
    choose_units(&mut w, "Points");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    open_properties(&mut w);
    assert_eq!(units_box(&w).as_deref(), Some("Inches"), "a new draft");
    choose_units(&mut w, "Didots");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], Value::Null);
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(setup(&mut w, page)["units"]["code"], "IN_F");
}

/// A scale chosen on the Drawing Scale tab gives the page its unit, and the box shows it until the person chooses units; units chosen are sent after the scale, so they win, in
/// the one undo step of the dialog.
#[test]
fn units_chosen_win_over_the_scales_and_the_dialog_is_one_undo_step() {
    let (mut w, _) = window_with_a_shape();
    let page = page_id(&w);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Drawing Scale"}));
    // Pre-defined scale, whose family box opens on Metric on every page: Architectural is chosen, then 1/4" = 1' 0" from the scale box.
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    press(&mut w, "pagesetup.scale.family");
    w.rest();
    press(&mut w, "pagesetup.scale.family.architectural");
    w.rest();
    press(&mut w, "pagesetup.scale.preset");
    w.rest();
    press(&mut w, "pagesetup.scale.arch_1_4");
    w.rest();
    press(&mut w, "pagesetup.tab.Page Properties");
    w.rest();
    assert_eq!(units_box(&w).as_deref(), Some("Feet (decimal)"), "the scale's unit, before a choice");
    choose_units(&mut w, "Feet and Inches");
    let steps = undo_steps(&w);
    ok(&mut w);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step for the scale and the units");
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Page setup"));
    let after = setup(&mut w, page);
    assert_eq!(after["scale"]["preset"], "arch_1_4", "the scale chosen");
    assert_eq!(after["units"]["code"], "F_I", "and the units chosen");
    assert!(near(after["drawing"]["units_per_inch"].as_f64().unwrap(), 48.0));
}

/// A new background page (Insert › Background Page...) starts on the units of the page whose setup it takes, and takes others chosen in the draft, in the dialog's one undo step.
#[test]
fn a_new_background_page_takes_the_units_chosen() {
    let (mut w, _) = window_with_a_shape();
    let page = page_id(&w);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Properties", "new": "background"}));
    assert_eq!(units_box(&w).as_deref(), Some("Inches"), "the drawing's units");
    choose_units(&mut w, "Centimeters");
    let steps = undo_steps(&w);
    ok(&mut w);
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Add background page"));
    let made = w.state().session().document().unwrap().pages.iter().find(|p| p.background).unwrap().id;
    assert_eq!(setup(&mut w, made)["units"]["code"], "CM");
    assert_eq!(setup(&mut w, page)["units"]["code"], "IN_F", "the page it took its setup from keeps its own");
}
