//! The Schedule stencils' drop dialogs: a person's drop of a calendar, a Gantt Chart frame or a timeline builds it with its defaults and opens DiaCraft's own
//! Calendar, Gantt Chart or Timeline dialog; OK sends one command, which builds again in one more undo step; Cancel and Escape keep the drop as it was built, with its one undo step; the menu
//! opens the same dialog; a program's drop opens none. The pointer and the keyboard are given to egui as a person's would be.

use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::support::{Window, move_to, press, run_command};

/// A right click of the pointer at a place of the window, as a person gives it.
fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    crate::support::Rest::rest(w);
}

fn page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn dialog(w: &Window) -> Json {
    w.state().window_state()["scheduleDialog"].clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// A window that shows the stencil `stencil`.
fn window_showing(stencil: &str) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("stencil.open", &json!({"id": stencil})).unwrap();
    assert!(w.state_mut().show_stencil(stencil));
    crate::support::Rest::rest(&mut w);
    w
}

/// Drags the tile `name` onto the page and gives the new shape's `ID`.
fn drop_tile(w: &mut Window, name: &str, x: f64, y: f64) -> u32 {
    let before = shape_ids(w);
    drag_tile_to(w, name, x, y);
    let after = shape_ids(w);
    *after.iter().find(|id| !before.contains(id)).unwrap_or_else(|| panic!("the tile {name} dropped nothing"))
}

/// The day cells of the calendar `id`: its members holding `User.CalDay`.
fn day_cells(w: &mut Window, id: u32) -> usize {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    doc.shape(&at)
        .unwrap()
        .children
        .iter()
        .filter(|m| {
            m.sheet.section(&diacraft_doc::SectionKey::new("User", None)).is_some_and(|s| s.row(&diacraft_doc::RowKey::name("CalDay")).is_some())
        })
        .count()
}

#[test]
fn a_months_drop_opens_the_calendar_dialog_and_ok_builds_the_month_asked_in_one_more_undo_step() {
    let mut w = window_showing("calendar");
    let steps = undo_steps(&w);
    let month = drop_tile(&mut w, "Month", 5.5, 4.5);
    assert_eq!(undo_steps(&w), steps + 1, "the drop built the month in one undo step");
    let d = dialog(&w);
    assert_eq!(d["command"], "calendar.configure", "{d}");
    assert_eq!(d["kind"], "month");
    assert_eq!(d["id"], json!(month));
    // February, with weeks from Sunday.
    press(&mut w, "schedule.month");
    press(&mut w, "schedule.month.item.1");
    press(&mut w, "schedule.first_weekday");
    press(&mut w, "schedule.first_weekday.item.6");
    let params = dialog(&w)["params"].clone();
    assert_eq!(params["month"], 2, "{params}");
    assert_eq!(params["first_weekday"], "sunday");
    press(&mut w, "schedule.ok");
    assert!(dialog(&w).is_null(), "OK closes it");
    assert_eq!(undo_steps(&w), steps + 2, "OK is one more undo step");
    let year = params["year"].as_i64().unwrap();
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    assert_eq!(day_cells(&mut w, month), if leap { 29 } else { 28 }, "the month of February built");
}

#[test]
fn cancel_and_escape_keep_the_drop_as_it_was_built_with_its_one_undo_step() {
    let mut w = window_showing("calendar");
    let steps = undo_steps(&w);
    let week = drop_tile(&mut w, "Week", 5.5, 4.5);
    assert!(!dialog(&w).is_null());
    let doc = w.state().session().document().unwrap().clone();
    press(&mut w, "schedule.cancel");
    assert!(dialog(&w).is_null());
    assert_eq!(undo_steps(&w), steps + 1, "only the drop is in the history");
    assert_eq!(w.state().session().document().unwrap(), &doc, "the drawing is as the drop left it");
    assert_eq!(day_cells(&mut w, week), 7);
    // The menu's Configure... opens the same dialog, and Escape closes it with nothing changed.
    run_command(&mut w, "edit.select", json!({"ids": [week]}));
    let on_week = at(&w, 5.5, 4.5);
    right_click(&mut w, on_week);
    press(&mut w, "menu.ShapeAction.Configure");
    assert_eq!(dialog(&w)["kind"], "week", "the menu opens the dialog");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null());
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn a_gantt_frames_drop_opens_the_gantt_chart_dialog_whose_ok_rebuilds_the_chart() {
    let mut w = window_showing("gantt");
    let steps = undo_steps(&w);
    let frame = drop_tile(&mut w, "Gantt Chart frame", 3.0, 6.0);
    let d = dialog(&w);
    assert_eq!(d["command"], "gantt.chart", "{d}");
    assert_eq!(d["params"]["tasks"], 5);
    assert_eq!(d["params"]["working_days"], json!(["monday", "tuesday", "wednesday", "thursday", "friday"]));
    // Saturday becomes a working day: one band of rest a week the less.
    press(&mut w, "schedule.working_days.saturday");
    press(&mut w, "schedule.ok");
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(undo_steps(&w), steps + 2);
    let answer = w.state_mut().execute("gantt.chart", &json!({"id": frame})).unwrap();
    assert_eq!(answer["tasks"], 5, "{answer}");
}

#[test]
fn a_timelines_drop_opens_the_timeline_dialog_and_a_refused_ok_stays_open_in_words() {
    let mut w = window_showing("timeline");
    let steps = undo_steps(&w);
    drop_tile(&mut w, "Block timeline", 5.5, 4.5);
    let d = dialog(&w);
    assert_eq!(d["command"], "timeline.configure", "{d}");
    assert_eq!(d["params"]["scale"], "months");
    // Marks every day over six months are past the cap: OK is refused in words and the dialog stays.
    press(&mut w, "schedule.scale");
    press(&mut w, "schedule.scale.item.0");
    press(&mut w, "schedule.ok");
    let d = dialog(&w);
    assert!(d["error"].as_str().is_some_and(|e| e.contains("at most 100 interim marks")), "{d}");
    assert_eq!(undo_steps(&w), steps + 1, "nothing was written");
    press(&mut w, "schedule.cancel");
    assert!(dialog(&w).is_null());
}

#[test]
fn a_programs_drop_opens_no_dialog() {
    let mut w = window_showing("calendar");
    let p = page(&w);
    run_command(&mut w, "shape.drop", json!({"master": "calendar.month", "page": p, "x": 5.0, "y": 5.0}));
    assert!(dialog(&w).is_null(), "a command opens no dialog");
}

/// Types `text` into the box named `name`, over what it held.
fn type_over(w: &mut Window, name: &str, text: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    crate::support::click(w, at);
    key(w, Key::A, crate::files::saving::ctrl());
    if text.is_empty() {
        key(w, Key::Delete, Modifiers::NONE);
    } else {
        type_text(w, text);
    }
}

/// Text that is no number in a number box is refused in words, naming the box, and the dialog stays open with nothing sent. An empty box
/// is left out, as before.
#[test]
fn a_number_box_that_holds_no_number_keeps_the_dialog_open_in_words() {
    let mut w = window_showing("gantt");
    let steps = undo_steps(&w);
    drop_tile(&mut w, "Gantt Chart frame", 3.0, 6.0);
    for wrong in ["abc", "nan", "inf", "3 days"] {
        type_over(&mut w, "schedule.tasks", wrong);
        press(&mut w, "schedule.ok");
        let d = dialog(&w);
        assert!(!d.is_null(), "{wrong:?}: the dialog closed");
        assert!(d["error"].as_str().is_some_and(|e| e.contains("Tasks") && e.contains("number")), "{wrong:?}: {d}");
        assert_eq!(undo_steps(&w), steps + 1, "{wrong:?}: nothing was written");
    }
    type_over(&mut w, "schedule.tasks", "");
    press(&mut w, "schedule.ok");
    assert!(dialog(&w).is_null(), "an empty box is left out: {}", dialog(&w));
    assert_eq!(w.state().ui_panics(), 0);
}
