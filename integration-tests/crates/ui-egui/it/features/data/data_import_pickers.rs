//! Browse of the Data Selector and of Quick Import with the desktop's native choosers, each of which runs on a thread of its own: the chooser
//! asked for is that of the kind of file wanted, and its answer goes into the box. The browser's chooser is in `file_host.rs`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::{DataPickers, FilePicker};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, edit_window_with};
use crate::support::{Rest, TempDir, Window, press, run_command};

type Asked = Arc<Mutex<Vec<&'static str>>>;

fn chooser(answer: PathBuf, asked: &Asked, name: &'static str) -> FilePicker {
    let asked = Arc::clone(asked);
    Arc::new(move || {
        asked.lock().unwrap().push(name);
        Some(answer.clone())
    })
}

fn click(w: &mut Window, button: &str) {
    press(w, button);
    w.rest();
}

fn path_of(w: &Window, dialog: &str) -> Value {
    w.state().window_state()[dialog]["path"].clone()
}

#[test]
fn browse_asks_the_chooser_of_the_kind_of_file_wanted() {
    let dir = TempDir::new("pickers");
    let path = dir.file("costs.csv");
    std::fs::write(&path, "ID,Name\n1,Ann\n").unwrap();
    let asked: Asked = Arc::default();
    let pickers = DataPickers {
        workbook: chooser(path.clone(), &asked, "workbook"),
        text: chooser(path.clone(), &asked, "text"),
        any: chooser(path.clone(), &asked, "any"),
    };
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_data_pickers(pickers));
    let chosen = json!(path.to_str().unwrap());
    run_command(&mut w, "window.dataSelector", json!({}));
    click(&mut w, "data.selector.next");
    click(&mut w, "data.selector.browse");
    assert_eq!(path_of(&w, "dataSelector"), chosen);
    click(&mut w, "data.selector.back");
    click(&mut w, "data.selector.source.csv");
    click(&mut w, "data.selector.next");
    assert_eq!(path_of(&w, "dataSelector"), json!(""), "another source starts with no file");
    click(&mut w, "data.selector.browse");
    assert_eq!(path_of(&w, "dataSelector"), chosen);
    run_command(&mut w, "window.quickImport", json!({}));
    click(&mut w, "data.quick.browse");
    assert_eq!(path_of(&w, "quickImport"), chosen);
    assert_eq!(*asked.lock().unwrap(), ["workbook", "text", "any"]);
}

#[test]
fn browse_without_a_chooser_says_to_type_the_path() {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "window.quickImport", json!({}));
    click(&mut w, "data.quick.browse");
    let message = w.state().window_state()["quickImport"]["message"].clone();
    assert!(message.as_str().is_some_and(|m| m.contains("type the path")), "{message}");
}

/// What the Data Selector says, once the chooser's thread has ended: the frames go on a few times, since the thread answers when it is done.
fn message_after_browse(w: &mut Window) -> Value {
    for _ in 0..200 {
        w.rest();
        let message = w.state().window_state()["dataSelector"]["message"].clone();
        if !message.is_null() {
            return message;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    Value::Null
}

#[test]
fn a_chooser_that_fails_is_said_and_does_not_look_like_cancel() {
    let failing: FilePicker = Arc::new(|| panic!("the dialog could not be started"));
    let pickers = DataPickers { workbook: Arc::clone(&failing), text: Arc::clone(&failing), any: failing };
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_data_pickers(pickers));
    run_command(&mut w, "window.dataSelector", json!({}));
    click(&mut w, "data.selector.next");
    click(&mut w, "data.selector.browse");
    let message = message_after_browse(&mut w);
    assert!(message.as_str().is_some_and(|m| m.contains("chooser")), "{message}");
    assert_eq!(path_of(&w, "dataSelector"), json!(""), "no file was chosen");
}

#[test]
fn a_chooser_that_the_person_cancels_says_nothing() {
    let cancelled: FilePicker = Arc::new(|| None);
    let pickers = DataPickers { workbook: Arc::clone(&cancelled), text: Arc::clone(&cancelled), any: cancelled };
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_data_pickers(pickers));
    run_command(&mut w, "window.dataSelector", json!({}));
    click(&mut w, "data.selector.next");
    click(&mut w, "data.selector.browse");
    for _ in 0..20 {
        w.rest();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(w.state().window_state()["dataSelector"]["message"].is_null(), "{}", w.state().window_state()["dataSelector"]);
}
