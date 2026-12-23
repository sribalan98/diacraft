//! The Print page of the File view while its job runs, and with a dialog over it.

use std::sync::Arc;

use egui::{Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use super::print::{Fake, Gate, THREE_ACROSS, drawing, office, open_print, state, two_papers, window_on};
use crate::edit::text::editing::key;
use crate::support::{Rest, TempDir, move_to, press};

/// A spooler that takes the first job of a print and in the meantime is told to stop.
struct CancelledAfterOne(Fake);

/// A spooler that takes the first job of a print and refuses the next.
struct RefusesTheSecond(Fake);

impl diacraft_ui_egui::PrintService for CancelledAfterOne {
    fn printers(&self) -> Vec<diacraft_ui_egui::PrinterInfo> {
        self.0.printers()
    }

    fn submit(&self, pdf: &[u8], job: &diacraft_ui_egui::PrintJob, cancel: &diacraft_ui_egui::PrintCancel) -> Result<String, String> {
        let taken = self.0.submit(pdf, job, cancel);
        cancel.cancel();
        taken
    }
}

impl diacraft_ui_egui::PrintService for RefusesTheSecond {
    fn printers(&self) -> Vec<diacraft_ui_egui::PrinterInfo> {
        self.0.printers()
    }

    fn submit(&self, pdf: &[u8], job: &diacraft_ui_egui::PrintJob, cancel: &diacraft_ui_egui::PrintCancel) -> Result<String, String> {
        if self.0.jobs().is_empty() { self.0.submit(pdf, job, cancel) } else { Err("the printer is out of paper".to_owned()) }
    }
}

/// The arrow keys and Page Up and Page Down turn the sheets of the Print page; with Page Setup over the page they are the dialog's, whose sliders and lists they move.
#[test]
fn the_keys_of_a_dialog_over_the_print_page_do_not_turn_its_sheets() {
    let dir = TempDir::new("print-dialog-keys");
    let mut w = window_on(drawing(&dir, &[("Wide", &THREE_ACROSS)]), [1280.0, 800.0], Some(Arc::new(office())), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.page_setup");
    w.rest();
    assert!(w.state().is_modal_open(), "Page Setup is over the page");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(state(&w)["sheet"], 1, "the keys turned the sheets behind the dialog");
}

/// A control that has the keyboard keeps the keys to itself: a press of Page Down with the focus on it does not turn the sheets behind it.
#[test]
fn the_keys_of_a_focused_control_do_not_turn_the_sheets() {
    let dir = TempDir::new("print-focus-keys");
    let mut w = window_on(drawing(&dir, &[("Wide", &THREE_ACROSS)]), [1280.0, 800.0], Some(Arc::new(office())), None);
    open_print(&mut w);
    w.rest();
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert!(w.query_all(By::new().predicate(|node| node.is_focused())).next().is_some(), "a control has the keyboard");
    key(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(state(&w)["sheet"], 1, "the keys turned the sheets under a focused control");
}

/// Sheets of two papers go as two jobs. Cancelled after the first is with the printer, the print says what went: the words that nothing was sent would have the person print it again.
#[test]
fn a_print_cancelled_between_its_jobs_does_not_say_that_nothing_was_sent() {
    let dir = TempDir::new("print-cancel-second");
    let service = Arc::new(CancelledAfterOne(office()));
    let app = diacraft_ui_egui::DiacraftApp::new(two_papers(&dir), None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app.with_print_service(Arc::clone(&service) as Arc<dyn diacraft_ui_egui::PrintService>), [1280.0, 800.0]);
    w.rest();
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    w.rest();
    assert_eq!(service.0.jobs().len(), 1, "the first paper went to the printer");
    let said = w.state().open_error().expect("the end is told").to_owned();
    assert!(!said.contains("before anything was sent"), "one job is with the printer, and the window says: {said}");
}

/// The same when a later job is refused: the words say how much is with the printer beside why the rest is not.
#[test]
fn a_print_whose_second_job_is_refused_says_what_is_with_the_printer() {
    let dir = TempDir::new("print-refused-second");
    let service = Arc::new(RefusesTheSecond(office()));
    let app = diacraft_ui_egui::DiacraftApp::new(two_papers(&dir), None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app.with_print_service(Arc::clone(&service) as Arc<dyn diacraft_ui_egui::PrintService>), [1280.0, 800.0]);
    w.rest();
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    w.rest();
    assert_eq!(service.0.jobs().len(), 1, "the first paper went to the printer");
    let said = w.state().open_error().expect("the end is told").to_owned();
    assert!(said.contains("1 of 2 jobs") && said.contains("The printer is out of paper."), "{said}");
    assert!(!said.contains("was not printed to"), "{said}");
}

/// While a job runs the printers are not listed again: what a screen reader is told of the button agrees with what is painted and what a click does.
#[test]
fn a_screen_reader_hears_that_refresh_is_off_while_a_print_runs() {
    let gate = Gate::shut();
    let service = Arc::new(Fake { submitting: Some(Arc::clone(&gate)), ..office() });
    let dir = TempDir::new("print-refresh-off");
    let mut w = window_on(drawing(&dir, &[("Wide", &THREE_ACROSS)]), [1280.0, 800.0], Some(service), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    for _ in 0..5 {
        w.step();
    }
    assert!(w.state().printing_now());
    let told: Vec<bool> = w.query_all_by_label("Refresh").map(|node| node.accesskit_node().is_disabled()).collect();
    assert_eq!(told, [true]);
    gate.release();
    w.rest();
}

/// The spooler may answer after another drawing took the place of the one that is printed: the words of the end name the drawing that was sent.
#[test]
fn the_end_of_a_print_names_the_drawing_that_was_printed() {
    let gate = Gate::shut();
    let service = Arc::new(Fake { submitting: Some(Arc::clone(&gate)), ..office() });
    let dir = TempDir::new("print-name");
    let mut w = window_on(drawing(&dir, &[("Wide", &THREE_ACROSS)]), [1280.0, 800.0], Some(service), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    for _ in 0..5 {
        w.step();
    }
    assert!(w.state().printing_now());
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.rest_holding();
    gate.release();
    w.rest();
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.starts_with("Sent print.vsdx to Office laser"), "print.vsdx was printed, and the window says: {said}");
}

/// The tip of a square of the sheet map gives the sheet the number its name and the page's own control give it.
#[test]
fn the_tip_of_the_first_square_of_the_sheet_map_says_sheet_1() {
    let dir = TempDir::new("print-map-tip");
    let mut w = window_on(drawing(&dir, &[("Wide", &THREE_ACROSS)]), [1280.0, 800.0], Some(Arc::new(office())), None);
    open_print(&mut w);
    w.rest();
    let square = w.state().element("print.map.1").expect("the map is drawn").rect.center();
    for _ in 0..3 {
        move_to(&mut w, square);
    }
    for _ in 0..60 {
        w.step();
    }
    let texts = w.output().shapes.iter().filter_map(|c| match &c.shape {
        egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
        _ => None,
    });
    let tip = texts.filter(|t| t.contains("(column 1, row 1)")).collect::<Vec<_>>();
    assert_eq!(tip, ["Sheet 1 (column 1, row 1)"]);
}
