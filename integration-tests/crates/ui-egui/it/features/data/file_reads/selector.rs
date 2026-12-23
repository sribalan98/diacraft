//! The Data Selector while its file is read: it says so, a later choice takes the place of an earlier one, and what the file said is kept.

use serde_json::json;

use super::{COSTS, Held, MORE, drawn, enabled, file, frames, replace, rows, state, told_that_the_drawing_changed, undo_steps, until_read, window};
use crate::edit::text::editing::type_text;
use crate::support::{TempDir, Window, press, run_command};

/// The Data Selector on its file page with the text file `path` typed.
fn on_the_file_page(w: &mut Window, path: &str) {
    run_command(w, "window.dataSelector", json!({}));
    press(w, "data.selector.source.csv");
    press(w, "data.selector.next");
    press(w, "data.selector.file");
    type_text(w, path);
}

/// The Data Selector on the page of the text file `path`, which the first read gave.
fn on_the_table_page(w: &mut Window, held: &Held, path: &str) {
    on_the_file_page(w, path);
    press(w, "data.selector.next");
    held.allow(1);
    until_read(w);
    assert_eq!(state(w, "dataSelector")["page"], json!("table"), "{}", state(w, "dataSelector"));
}

#[test]
fn next_waits_for_the_file_and_the_dialog_says_that_it_reads() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-next");
    on_the_file_page(&mut w, &file(&dir, "costs.csv", COSTS));
    press(&mut w, "data.selector.next");
    held.until_begun(&mut w, 1);
    let said = state(&w, "dataSelector");
    assert_eq!((&said["page"], &said["reading"]), (&json!("file"), &json!(true)), "{said}");
    assert!(drawn(&w, "data.selector.reading"), "the dialog says that it reads");
    for (name, live) in [("data.selector.next", false), ("data.selector.finish", false), ("data.selector.cancel", true), ("data.selector.back", true)]
    {
        assert_eq!(enabled(&w, name), live, "{name}");
    }
    held.allow_all();
    until_read(&mut w);
    let said = state(&w, "dataSelector");
    assert_eq!((&said["page"], &said["reading"]), (&json!("table"), &json!(false)), "{said}");
    assert_eq!(said["headings"], json!(["ID", "Name", "Cost"]));
    assert!(!drawn(&w, "data.selector.reading"));
}

#[test]
fn cancel_while_the_file_is_read_closes_the_dialog_and_imports_nothing() {
    for finish in [false, true] {
        let held = Held::default();
        let mut w = window(&held);
        let dir = TempDir::new("reads-cancel");
        on_the_file_page(&mut w, &file(&dir, "costs.csv", COSTS));
        press(&mut w, if finish { "data.selector.finish" } else { "data.selector.next" });
        held.until_begun(&mut w, 1);
        press(&mut w, "data.selector.cancel");
        assert!(state(&w, "dataSelector").is_null(), "the dialog closes at once");
        held.allow_all();
        until_read(&mut w);
        assert!(state(&w, "dataSelector").is_null() && rows(&w).is_empty(), "the answer came to nobody");
        assert!(!told_that_the_drawing_changed(&w), "the person knows: they chose Cancel");
    }
}

#[test]
fn back_lets_go_of_the_read() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-back");
    on_the_file_page(&mut w, &file(&dir, "costs.csv", COSTS));
    press(&mut w, "data.selector.next");
    held.until_begun(&mut w, 1);
    press(&mut w, "data.selector.back");
    held.allow_all();
    until_read(&mut w);
    let said = state(&w, "dataSelector");
    assert_eq!((&said["page"], &said["reading"]), (&json!("source"), &json!(false)), "the answer moves no page: {said}");
}

/// The table is asked for with a semicolon and then with a tab while the file is read: the first answer comes first and is never shown.
#[test]
fn a_later_choice_takes_the_place_of_the_read_before_it() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-order");
    let path = file(&dir, "costs.csv", COSTS);
    on_the_table_page(&mut w, &held, &path);
    press(&mut w, "data.selector.delimiter.semicolon");
    held.until_begun(&mut w, 2);
    press(&mut w, "data.selector.delimiter.tab");
    frames(&mut w);
    assert_eq!(held.begun().len(), 2, "one thread at a time reads the file");
    assert!(!enabled(&w, "data.selector.next"), "Next waits for the table as it is chosen now");
    held.allow(2);
    held.until_begun(&mut w, 3);
    let said = state(&w, "dataSelector");
    assert_eq!((&said["delimiter"], &said["reading"]), (&json!(","), &json!(true)), "the answer with a semicolon is not shown: {said}");
    held.allow_all();
    until_read(&mut w);
    let said = state(&w, "dataSelector");
    assert_eq!((&said["delimiter"], &said["reading"]), (&json!("\t"), &json!(false)), "{said}");
    assert_eq!((held.params(2)["delimiter"].clone(), held.params(3)["delimiter"].clone()), (json!(";"), json!("tab")));
    assert_eq!(held.most_at_once(), 1);
}

#[test]
fn a_choice_that_was_read_before_reads_nothing_until_the_file_changes() {
    let held = Held::free();
    let mut w = window(&held);
    let dir = TempDir::new("reads-kept");
    let path = file(&dir, "costs.csv", COSTS);
    on_the_table_page(&mut w, &held, &path);
    held.allow_all();
    let headings = |w: &mut Window| {
        press(w, "data.selector.headers");
        until_read(w);
        state(w, "dataSelector")["rowsKept"].clone()
    };
    assert_eq!((headings(&mut w), held.begun().len()), (json!(4), 2), "the headings are a row now");
    assert_eq!((headings(&mut w), held.begun().len()), (json!(3), 2), "the table as it was first read is kept");
    assert_eq!((headings(&mut w), held.begun().len()), (json!(4), 2), "and so is the other");
    // Next to the key page asks what the table itself said.
    press(&mut w, "data.selector.next");
    press(&mut w, "data.selector.next");
    until_read(&mut w);
    assert_eq!((state(&w, "dataSelector")["page"].clone(), held.begun().len()), (json!("key"), 2));
    press(&mut w, "data.selector.back");
    press(&mut w, "data.selector.back");
    std::fs::write(&path, MORE).unwrap();
    assert_eq!((headings(&mut w), held.begun().len()), (json!(4), 3), "a file that has changed is read again");
}

/// While Finish waits for the file nothing can be chosen but Cancel. The rows come in one step of Undo.
#[test]
fn finish_waits_for_the_file_and_imports_it_in_one_step() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-finish");
    let path = file(&dir, "costs.csv", COSTS);
    on_the_table_page(&mut w, &held, &path);
    let steps = undo_steps(&w);
    press(&mut w, "data.selector.finish");
    held.until_begun(&mut w, 2);
    assert_eq!(held.begun()[1], "data.import");
    assert!(rows(&w).is_empty() && state(&w, "dataSelector")["reading"] == json!(true));
    for (name, live) in
        [("data.selector.headers", false), ("data.selector.back", false), ("data.selector.finish", false), ("data.selector.cancel", true)]
    {
        assert_eq!(enabled(&w, name), live, "{name}");
    }
    held.allow_all();
    until_read(&mut w);
    assert!(state(&w, "dataSelector").is_null(), "{}", state(&w, "dataSelector"));
    assert_eq!((rows(&w), undo_steps(&w)), (vec![3], steps + 1));
    assert_eq!(held.begun().len(), 2, "the import read the file once");
}

#[test]
fn an_import_whose_drawing_was_replaced_while_the_file_was_read_puts_nothing_in_the_new_one() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-replaced");
    on_the_file_page(&mut w, &file(&dir, "costs.csv", COSTS));
    press(&mut w, "data.selector.finish");
    held.until_begun(&mut w, 1);
    replace(&mut w);
    frames(&mut w);
    assert!(told_that_the_drawing_changed(&w), "{:?}", w.state().notice());
    held.allow_all();
    until_read(&mut w);
    assert!(rows(&w).is_empty(), "the file chosen for the old drawing went into the new one");
}

#[test]
fn a_reader_that_panics_is_a_refusal_in_words_and_the_dialog_stays() {
    let held = Held::free();
    held.with(|gate| gate.breaks = true);
    let mut w = window(&held);
    let dir = TempDir::new("reads-panic");
    on_the_file_page(&mut w, &file(&dir, "costs.csv", COSTS));
    for button in ["data.selector.next", "data.selector.finish"] {
        press(&mut w, button);
        until_read(&mut w);
        let said = state(&w, "dataSelector");
        assert_eq!((&said["page"], &said["reading"]), (&json!("file"), &json!(false)), "{said}");
        assert!(said["message"].as_str().is_some_and(|words| words.contains("the reader broke")), "{button}: {said}");
    }
    held.with(|gate| gate.breaks = false);
    press(&mut w, "data.selector.next");
    until_read(&mut w);
    assert_eq!(state(&w, "dataSelector")["page"], json!("table"), "the next read is made");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Select Rows waits for the rows, and Select Columns chosen meanwhile opens in its place.
#[test]
fn a_box_opens_when_its_rows_are_read_unless_another_was_chosen() {
    let held = Held::default();
    let mut w = window(&held);
    let dir = TempDir::new("reads-box");
    let path = file(&dir, "costs.csv", COSTS);
    on_the_table_page(&mut w, &held, &path);
    press(&mut w, "data.selector.next");
    press(&mut w, "data.selector.selectRows");
    held.until_begun(&mut w, 2);
    assert!(state(&w, "dataSelector")["box"].is_null());
    press(&mut w, "data.selector.selectColumns");
    held.allow_all();
    until_read(&mut w);
    assert_eq!(state(&w, "dataSelector")["box"], json!("columns"));
    press(&mut w, "data.box.cancel");
    press(&mut w, "data.selector.selectRows");
    until_read(&mut w);
    assert_eq!(state(&w, "dataSelector")["box"], json!("rows"));
}
