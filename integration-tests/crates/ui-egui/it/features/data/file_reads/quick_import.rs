//! Quick Import while its file is read: Cancel stops it before a row is imported, and the file is read once.

use serde_json::{Value, json};

use super::{COSTS, Held, enabled, file, frames, replace, rows, state, told_that_the_drawing_changed, undo_steps, until_read, window};
use crate::edit::text::editing::type_text;
use crate::support::{TempDir, Window, press, run_command};

fn start(w: &mut Window, path: &str) {
    run_command(w, "window.quickImport", json!({}));
    press(w, "data.quick.file");
    type_text(w, path);
    press(w, "data.quick.done");
}

fn first_phase(w: &Window) -> Value {
    state(w, "quickImport")["phases"][0].clone()
}

#[test]
fn the_first_phase_says_that_the_file_is_read_and_cancel_stops_it() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-quick-cancel");
    start(&mut w, &file(&dir, "costs.csv", COSTS));
    held.until_begun(&mut w, 1);
    assert_eq!((&first_phase(&w)["state"], &first_phase(&w)["words"]), (&json!("waiting"), &json!("Reading costs.csv...")), "{}", first_phase(&w));
    assert!(enabled(&w, "data.quick.cancel"), "nothing is imported yet");
    press(&mut w, "data.quick.cancel");
    assert!(state(&w, "quickImport").is_null());
    held.allow_all();
    until_read(&mut w);
    assert!(rows(&w).is_empty(), "the answer came to nobody");
}

#[test]
fn the_file_is_read_once_and_its_rows_come_in_one_step() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-quick");
    let steps = undo_steps(&w);
    start(&mut w, &file(&dir, "costs.csv", COSTS));
    held.until_begun(&mut w, 1);
    held.allow_all();
    until_read(&mut w);
    let said = state(&w, "quickImport");
    assert_eq!(said["stage"], json!("done"), "{said}");
    assert_eq!(first_phase(&w)["words"], json!("3 columns, 3 rows"));
    assert_eq!((rows(&w), undo_steps(&w)), (vec![3], steps + 1));
    assert_eq!(held.begun(), ["data.import"]);
    assert!(!enabled(&w, "data.quick.cancel"), "the rows are imported: there is nothing to cancel");
}

#[test]
fn a_file_that_cannot_be_imported_says_why_and_changes_nothing() {
    let held = Held::free();
    let mut w = window(&held);
    let dir = TempDir::new("reads-quick-bad");
    let steps = undo_steps(&w);
    start(&mut w, &file(&dir, "costs.csv", ""));
    until_read(&mut w);
    let said = state(&w, "quickImport");
    assert_eq!((&said["stage"], &said["phases"][0]["state"]), (&json!("failed"), &json!("failed")), "{said}");
    assert!(said["message"].as_str().is_some_and(|words| words.contains("costs.csv")), "{said}");
    assert_eq!((rows(&w), undo_steps(&w)), (vec![], steps));
}

#[test]
fn a_quick_import_whose_drawing_was_replaced_puts_nothing_in_the_new_one() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-quick-replaced");
    start(&mut w, &file(&dir, "costs.csv", COSTS));
    held.until_begun(&mut w, 1);
    replace(&mut w);
    frames(&mut w);
    assert!(told_that_the_drawing_changed(&w), "{:?}", w.state().notice());
    held.allow_all();
    until_read(&mut w);
    assert!(rows(&w).is_empty(), "the file chosen for the old drawing went into the new one");
}
