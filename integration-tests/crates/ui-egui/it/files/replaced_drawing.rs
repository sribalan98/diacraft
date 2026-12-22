//! A file chooser, a card or a dialog answers only the drawing it was opened for: what a new drawing does to what was asked of the one before it, and the one file dialog at a time of every
//! chooser of the window.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_ui_egui::{DataPickers, DiacraftApp, ExportPicker, FileHost, FilePicker, render_worker::bundled_drawer};
use egui::Key;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, edit_window_with, key};
use crate::features::data::callout_fields::window_with_a_data_callout;
use crate::features::org::org_families::{right_click, with_chart};
use crate::files::saving::ctrl_shift;
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, fast_window, press, run_command};

/// A chooser that stays up until the test answers it, and, so that a failing test ends, answers nothing after 20 s.
fn held() -> (Sender<Option<PathBuf>>, FilePicker) {
    let (answer, waiting): (_, Receiver<Option<PathBuf>>) = channel();
    let waiting = Mutex::new(waiting);
    let picker: FilePicker = Arc::new(move || waiting.lock().unwrap().recv_timeout(Duration::from_secs(20)).ok().flatten());
    (answer, picker)
}

/// The same for a chooser that is told the name it starts with.
fn held_export() -> (Sender<Option<PathBuf>>, ExportPicker) {
    let (answer, picker) = held();
    (answer, Arc::new(move |_suggestion: String| picker()))
}

/// The word `ui.inspect` gives for the file dialog that is up.
fn file_dialog(w: &Window) -> Value {
    w.state().window_state()["fileDialog"].clone()
}

/// Draws until the window has no file dialog up: the thread of a chooser answers in its own time.
fn until_no_dialog(w: &mut Window) {
    for _ in 0..4_000 {
        w.step();
        if file_dialog(w).is_null() {
            w.rest();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("a file dialog stayed up: {}", file_dialog(w));
}

/// Puts a new drawing in the place of the window's, as a program does, while a chooser is up.
fn replace_while_up(w: &mut Window) {
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.rest_holding();
}

fn told_that_the_drawing_changed(w: &Window) -> bool {
    w.state().notice().is_some_and(|n| n.contains("The drawing changed, so nothing was saved, exported or put in."))
}

#[test]
fn a_pdf_dialog_answered_after_new_does_not_print_the_new_drawing() {
    let dir = TempDir::new("print-after-new");
    let target = dir.file("old.pdf");
    std::fs::write(&target, b"the person's file, which the dialog was told to replace").unwrap();
    let before = std::fs::read(&target).unwrap();
    let (answer, picker) = held_export();
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_print_pdf_picker(picker));
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    press(&mut w, "print.start");
    w.rest_holding();
    assert_eq!(file_dialog(&w), "print");
    replace_while_up(&mut w);
    answer.send(Some(target.clone())).unwrap();
    until_no_dialog(&mut w);
    assert!(std::fs::read(&target).unwrap() == before, "the new drawing was printed over the file chosen for the old one");
    assert!(told_that_the_drawing_changed(&w), "{:?}", w.state().notice());
}

#[test]
fn a_print_from_a_master_window_onto_the_drawings_own_file_is_refused_as_the_drawings_own_file() {
    let dir = TempDir::new("print-own-master");
    let own = dir.file("mine.vsdx");
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_print_pdf_picker(Arc::new(|_| None)));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "file.save_as", json!({"path": own.to_str().unwrap()}));
    let before = std::fs::read(&own).expect("the drawing is saved");
    let master = w.state().session().document().and_then(|doc| doc.masters.iter().next().map(|m| m.id)).expect("a master");
    run_command(&mut w, "master.edit", json!({"master": master}));
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    run_command(&mut w, "print.start", json!({"path": own.to_str().unwrap()}));
    assert!(std::fs::read(&own).unwrap() == before, "the master was written over the drawing's own file");
    assert!(w.state().open_error().is_some_and(|e| e.contains("own file")), "{:?}", w.state().open_error());
}

#[test]
fn the_cards_and_boxes_about_a_drawing_close_when_another_takes_its_place() {
    let mut left = Vec::new();
    for command in ["window.protection", "window.rulerGrid", "window.selectByType", "window.customProperties", "window.newComment"] {
        let mut w = edit_window_with([1280.0, 900.0], |app| app);
        drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
        run_command(&mut w, command, json!({}));
        let open = |w: &Window| w.state().is_modal_open() || w.state().element("comments.compose").is_some();
        assert!(open(&w), "{command} opened");
        run_command(&mut w, "file.new", json!({}));
        if open(&w) {
            left.push(command);
        }
    }
    assert!(left.is_empty(), "still open over the new drawing: {left:?}");
}

/// Puts a new drawing in the place of the window's while the box `what` is up, and notes it in `left` if it stays up.
fn close_with_a_new_drawing(w: &mut Window, what: &'static str, left: &mut Vec<&'static str>) {
    assert!(w.state().is_modal_open(), "{what} opened");
    run_command(w, "file.new", json!({}));
    if w.state().is_modal_open() {
        left.push(what);
    }
}

#[test]
fn the_callout_calendar_and_subordinates_boxes_close_when_another_drawing_takes_the_place_of_theirs() {
    let mut left = Vec::new();

    let (mut w, _, callout) = window_with_a_data_callout(true);
    run_command(&mut w, "window.calloutFields", json!({"id": callout}));
    close_with_a_new_drawing(&mut w, "Configure Callout", &mut left);

    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("stencil.open", &json!({"id": "calendar"})).unwrap();
    assert!(w.state_mut().show_stencil("calendar"));
    w.rest();
    drag_tile_to(&mut w, "Month", 5.5, 4.5);
    close_with_a_new_drawing(&mut w, "the calendar's box", &mut left);

    let (mut w, [boss, ..]) = with_chart([1400.0, 900.0]);
    let corners = diacraft_engine::draw::shape_corners(w.state().session().document().unwrap(), 1, boss).unwrap();
    let (x, y) = (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0);
    let on_boss = at(&w, x, y);
    run_command(&mut w, "edit.select", json!({"ids": [boss]}));
    right_click(&mut w, on_boss);
    press(&mut w, "menu.ShapeAction.SubordinateOptions");
    press(&mut w, "menu.ShapeAction.ArrangeSubs");
    close_with_a_new_drawing(&mut w, "Arrange Subordinates", &mut left);

    assert!(left.is_empty(), "still open over the new drawing: {left:?}");
}

#[test]
fn every_chooser_of_the_window_counts_as_the_one_file_dialog() {
    let nothing: FilePicker = Arc::new(|| None);
    let other = |w: &mut Window, word: &str, answer: Sender<Option<PathBuf>>| {
        w.rest_holding();
        assert_eq!(file_dialog(w), word);
        assert!(!w.state().can_pick_file(), "Open waits while {word} is up");
        answer.send(None).unwrap();
        until_no_dialog(w);
        assert!(w.state().can_pick_file(), "Open works again after {word}");
    };

    let (answer, picker) = held();
    let (_, results) = held_export();
    let open = Arc::clone(&nothing);
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_compare_pickers(picker, results).with_file_picker(open));
    run_command(&mut w, "window.compareDrawings", json!({}));
    press(&mut w, "compare.browse");
    other(&mut w, "compareDrawing", answer);

    let (answer, picker) = held();
    let pickers = DataPickers { workbook: Arc::clone(&picker), text: Arc::clone(&picker), any: picker };
    let open = Arc::clone(&nothing);
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_data_pickers(pickers).with_file_picker(open));
    run_command(&mut w, "window.quickImport", json!({}));
    press(&mut w, "data.quick.browse");
    other(&mut w, "dataFile", answer);

    let (answer, picker) = held_export();
    let open = Arc::clone(&nothing);
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_csv_picker(picker).with_file_picker(open));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.tab", json!({"tab": "Review"}));
    for button in ["ribbon.Review.ShapeReports", "reports.run", "runreport.format.csv"] {
        press(&mut w, button);
        w.rest();
    }
    press(&mut w, "runreport.browse");
    other(&mut w, "reportFile", answer);

    let (answer, picker) = held();
    let mut session = Session::new();
    session.execute("file.new", &json!({"template": "organization_chart_wizard"})).unwrap();
    let app =
        DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_employee_picker(picker).with_file_picker(Arc::clone(&nothing));
    let mut w = fast_window(app, [1440.0, 900.0]);
    w.rest();
    for button in ["tab.Org Chart", "ribbon.Org Chart.OrgChartDataImport"] {
        press(&mut w, button);
        w.rest();
    }
    w.get_by_label("Browse…").click();
    w.step();
    w.step();
    other(&mut w, "employeeTable", answer);

    let (answer, picker) = held();
    let open = Arc::clone(&nothing);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_dictionary_picker(picker).with_file_picker(open));
    run_command(&mut w, "window.customDictionaries", json!({}));
    press(&mut w, "dictionaries.add");
    other(&mut w, "dictionary", answer);
}

#[test]
fn a_chooser_whose_dialog_a_new_drawing_closed_stays_the_file_dialog_and_puts_nothing_in() {
    let dir = TempDir::new("data-after-new");
    let chosen = dir.file("costs.csv");
    std::fs::write(&chosen, "ID,Name\n1,Ann\n").unwrap();
    let (answer, picker) = held();
    let pickers = DataPickers { workbook: Arc::clone(&picker), text: Arc::clone(&picker), any: picker };
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_data_pickers(pickers));
    run_command(&mut w, "window.quickImport", json!({}));
    press(&mut w, "data.quick.browse");
    w.rest_holding();
    run_command(&mut w, "file.new", json!({}));
    assert_eq!(file_dialog(&w), "dataFile", "the desktop's dialog is still on the screen");
    answer.send(Some(chosen)).unwrap();
    until_no_dialog(&mut w);
    assert!(told_that_the_drawing_changed(&w), "{:?}", w.state().notice());
}

#[test]
fn a_drawing_chosen_after_new_is_still_opened() {
    let dir = TempDir::new("open-after-new");
    let chosen = dir.file("other.vsdx");
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("file.save_as", &json!({"path": chosen.to_str().unwrap()})).unwrap();
    let (answer, picker) = held();
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_picker(picker));
    let ctx = w.ctx.clone();
    w.state_mut().pick_and_open(&ctx);
    w.rest_holding();
    replace_while_up(&mut w);
    answer.send(Some(chosen)).unwrap();
    until_no_dialog(&mut w);
    assert_eq!(w.state().window_title(), "other.vsdx - DiaCraft");
    assert!(!told_that_the_drawing_changed(&w), "a drawing to open is not about the drawing that was in the window");
}

#[test]
fn a_dictionary_chosen_after_new_is_still_added() {
    let dir = TempDir::new("dictionary-after-new");
    let chosen = dir.file("Herbs.dic");
    std::fs::write(&chosen, "sorrel\ntansy\n").unwrap();
    let (answer, picker) = held();
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_dictionary_picker(picker));
    run_command(&mut w, "window.customDictionaries", json!({}));
    press(&mut w, "dictionaries.add");
    w.rest_holding();
    run_command(&mut w, "file.new", json!({}));
    answer.send(Some(chosen)).unwrap();
    until_no_dialog(&mut w);
    let list = w.state_mut().execute("dictionary.list", &json!({})).unwrap();
    assert_eq!(list[0]["name"], "Herbs", "{list}");
    assert!(!told_that_the_drawing_changed(&w), "a dictionary is not about the drawing");
}

/// The browser names a file with a card of the window's own, which is a chooser like the desktop's.
#[test]
fn the_card_that_names_a_file_closes_when_another_drawing_takes_the_place_of_its_own() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    key(&mut w, Key::S, ctrl_shift());
    assert!(w.state().name_card_open());
    run_command(&mut w, "file.new", json!({}));
    assert!(!w.state().name_card_open(), "the card was about the drawing that is gone");
    assert!(told_that_the_drawing_changed(&w), "{:?}", w.state().notice());
    assert!(page.delivered_names().is_empty());
}
