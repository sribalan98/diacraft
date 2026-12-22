//! What replaces the drawing while a master window of it is open: File > New asks about each window with changes as File > Open does, and what a program asks for is refused
//! as the engine refuses it.

use std::sync::mpsc::Sender;

use std::sync::Arc;

use diacraft_engine::prefs::RecentStore;
use diacraft_ui_egui::ControlRequest;

use super::*;
use crate::host::stencil_fetch::{Fake, browser_window, file as stencil_file, in_the_browser};
use crate::stencils::stencil_wait::frames;
use crate::support::{call, controlled, controlled_with, press};

/// The engine's words for a drawing that may not be replaced while a master window of it is open.
const REFUSED: &str = "A master window of this drawing is open: close it with Update or not, then open another drawing.";

/// The words of a card that is up because a new drawing is to be made.
const NEW_WORDS: &str = "A new drawing replaces this one. Changes that are not saved will be lost.";

/// A window with a control channel, and in it a saved drawing with a window of one of its masters behind it. → the window, its inbox, the drawing's folder.
fn controlled_with_a_master_window() -> (Window, Sender<ControlRequest>, TempDir) {
    let dir = TempDir::new("program-open-master-window");
    let (mut w, tx) = controlled();
    run_command(&mut w, "file.new", json!({}));
    a_parked_master_window_with_changes(&mut w, &dir);
    (w, tx, dir)
}

/// The drawing and its master window are as they were.
fn assert_kept(w: &mut Window) {
    w.rest();
    assert_eq!(w.state().window_title(), "plan.diacraft - DiaCraft");
    assert_eq!(document_ids(w), ["drawing", "master:1"]);
}

/// Runs `engine.execute` of `command` over the control channel, expects the engine's refusal, and nothing changed.
fn assert_a_program_is_refused(w: &mut Window, tx: &Sender<ControlRequest>, command: &str, params: Value) {
    let why = call(w, tx, "engine.execute", json!({"command": command, "params": params})).expect_err("the request is refused");
    assert!(why.contains(REFUSED), "{why}");
    assert_kept(w);
}

#[test]
fn a_programs_file_open_is_refused_while_a_master_window_of_the_drawing_is_open() {
    let (mut w, tx, dir) = controlled_with_a_master_window();
    let other = saved_drawing(&dir);
    assert_a_program_is_refused(&mut w, &tx, "file.open", json!({"path": other.to_str().unwrap()}));
}

#[test]
fn a_programs_new_drawing_from_a_template_file_is_refused_while_a_master_window_of_the_drawing_is_open() {
    let (mut w, tx, dir) = controlled_with_a_master_window();
    let template = dir.file("house.diacraft-template");
    let mut other = Session::new();
    other.execute("file.new", &json!({})).unwrap();
    other.execute("file.save_as", &json!({"path": template.to_str().unwrap()})).unwrap();
    assert_a_program_is_refused(&mut w, &tx, "file.new", json!({"template": template.to_str().unwrap()}));
}

#[test]
fn a_programs_open_of_a_recent_drawing_is_refused_while_a_master_window_of_the_drawing_is_open() {
    let (mut w, tx, dir) = controlled_with_a_master_window();
    let other = saved_drawing(&dir);
    assert_a_program_is_refused(&mut w, &tx, "window.recent", json!({"action": "open", "path": other.to_str().unwrap()}));
}

/// A drawing's row of the title bar's search, run by a program, is opened in the next frame as `window.recent` opens one, and refused as it is.
#[test]
fn a_programs_run_of_a_drawing_in_the_search_is_refused_while_a_master_window_of_the_drawing_is_open() {
    let dir = TempDir::new("search-open-master-window");
    let other = saved_drawing(&dir);
    let mut store = RecentStore::in_memory();
    store.add(&other).unwrap();
    let (mut w, _tx) = controlled_with(|app| app.with_recent(store));
    run_command(&mut w, "file.new", json!({}));
    a_parked_master_window_with_changes(&mut w, &dir);
    let listed = w.state_mut().execute("window.search", &json!({"query": "plan.vsdx"})).unwrap();
    w.rest();
    let row = listed["rows"].as_array().unwrap().iter().position(|row| row["kind"] == "drawing").expect("the drawing has a row");
    run_command(&mut w, "window.search", json!({"run": row}));
    assert!(w.state().notice().is_some_and(|words| words.contains(REFUSED)), "{:?}", w.state().notice());
    assert_kept(&mut w);
}

/// Ctrl+N, and the window runs until what follows it is done.
fn new_by_the_key(w: &mut Window) {
    key_without_waiting(w, egui::Key::N, ctrl());
    w.rest();
}

/// A window with a saved drawing and behind it a window of one of its masters with changes. → the window, its folder, the file, the master's id and the window's name.
fn a_window_with_a_master_window() -> (Window, TempDir, PathBuf, Value, String) {
    let dir = TempDir::new("new-master-window");
    let mut w = window(None, &Asked::default());
    let (path, master, title) = a_parked_master_window_with_changes(&mut w, &dir);
    (w, dir, path, master, title)
}

/// The window shows a new drawing, with no file, and no master window is open.
fn assert_new_drawing(w: &mut Window) {
    assert!(!w.state().prompt_open());
    assert!(w.state().window_title().starts_with("Drawing"), "{}", w.state().window_title());
    assert_eq!(document_ids(w), ["drawing"]);
}

#[test]
fn file_new_by_its_key_asks_about_a_master_window_of_the_drawing_and_cancel_keeps_everything() {
    let (mut w, _dir, _, _, title) = a_window_with_a_master_window();
    new_by_the_key(&mut w);
    assert!(w.state().prompt_open(), "the changes of the master window would be lost");
    heading(&w, &title);
    w.get_by_label(NEW_WORDS);
    press_to_the_end(&mut w, "prompt.cancel");
    assert!(!w.state().prompt_open());
    assert_kept(&mut w);
}

#[test]
fn dont_save_of_a_master_window_makes_a_new_drawing_and_leaves_the_master_as_it_was() {
    let (mut w, _dir, path, master, title) = a_window_with_a_master_window();
    new_by_the_key(&mut w);
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_new_drawing(&mut w);
    assert_eq!(shapes_in_the_file(&path, &master), 0);
}

#[test]
fn save_of_a_master_window_updates_the_master_and_asks_about_the_drawing_before_the_new_one() {
    let (mut w, _dir, path, master, title) = a_window_with_a_master_window();
    new_by_the_key(&mut w);
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.save");
    heading(&w, "plan.diacraft");
    press_to_the_end(&mut w, "prompt.save");
    assert_new_drawing(&mut w);
    assert_eq!(shapes_in_the_file(&path, &master), 1, "the box is in the saved master");
}

#[test]
fn the_blank_drawing_tile_asks_about_a_master_window_of_the_drawing() {
    let (mut w, _dir, _, _, title) = a_window_with_a_master_window();
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press_to_the_end(&mut w, "backstage.tile.blank");
    assert!(w.state().prompt_open(), "the changes of the master window would be lost");
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_new_drawing(&mut w);
}

#[test]
fn a_template_asks_about_a_master_window_of_the_drawing_and_is_made_without_it() {
    let (mut w, _dir, _, _, title) = a_window_with_a_master_window();
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    run_command(&mut w, "window.templateDetail", json!({"template": "basic_flowchart"}));
    press_to_the_end(&mut w, "backstage.detail.create");
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_new_drawing(&mut w);
}

#[test]
fn a_startup_wizard_asks_about_a_master_window_of_the_drawing_and_makes_its_chart_without_it() {
    let (mut w, _dir, _, _, title) = a_window_with_a_master_window();
    run_command(&mut w, "window.templateDetail", json!({"template": "organization_chart_wizard"}));
    press_to_the_end(&mut w, "backstage.detail.create");
    w.get_by_label("Start with an empty chart").click();
    w.rest();
    press_to_the_end(&mut w, "wizard.finish");
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_new_drawing(&mut w);
    assert_eq!(w.state().session().stencils().open_builtins(), ["orgchart"]);
}

#[test]
fn a_new_drawing_asks_about_the_master_window_in_front() {
    let (mut w, _dir, path, master, title) = a_window_with_a_master_window();
    run_command(&mut w, "document.activate", json!({"document": "master:1"}));
    new_by_the_key(&mut w);
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_new_drawing(&mut w);
    assert_eq!(shapes_in_the_file(&path, &master), 0);
}

#[test]
fn a_new_drawing_does_not_ask_about_a_master_window_of_a_stencil_which_stays_open() {
    let dir = TempDir::new("new-keeps-stencil-window");
    let mut w = window(None, &Asked::default());
    let id = a_stencils_master_window_in_front(&mut w, &dir);
    new_by_the_key(&mut w);
    assert!(!w.state().prompt_open(), "nothing is lost: the stencil and its window stay");
    assert!(w.state().window_title().starts_with("Drawing"), "{}", w.state().window_title());
    assert_eq!(document_ids(&mut w), ["drawing", &format!("stencil:{id}"), "master:1"]);
}

/// In a browser, File > New of the block diagram, with a window of a master of the drawing open behind it, and Don't Save to both questions. → the window, on the card that waits for the stencils' files.
fn a_template_that_waits(host: &Arc<Fake>) -> Window {
    let mut w = browser_window(host, [1280.0, 800.0]);
    let (master, _) = new_master(&mut w, None);
    run_command(&mut w, "master.edit", json!({"master": master}));
    draw_a_box(&mut w);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    run_command(&mut w, "window.templateDetail", json!({"template": "block_diagram"}));
    press(&mut w, "backstage.detail.create");
    press(&mut w, "prompt.dont_save");
    press(&mut w, "prompt.dont_save");
    frames(&mut w, 3);
    assert!(w.state().is_gathering_stencils(), "the template waits");
    w
}

#[test]
fn a_waiting_template_is_made_without_the_master_window_once_its_stencils_have_come() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = a_template_that_waits(&host);
        host.answer("blocks", stencil_file("blocks"));
        host.answer("blocks-raised", stencil_file("blocks-raised"));
        frames(&mut w, 3);
        w.rest();
        assert_eq!(document_ids(&mut w), ["drawing"]);
        assert_eq!(w.state().session().stencils().open_builtins(), ["blocks-raised", "blocks"], "the drawing from the template");
    });
}

#[test]
fn cancel_on_a_waiting_template_keeps_the_master_window() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = a_template_that_waits(&host);
        press(&mut w, "loading.cancel");
        frames(&mut w, 3);
        w.rest();
        assert_eq!(document_ids(&mut w), ["drawing", "master:1"]);
    });
}
