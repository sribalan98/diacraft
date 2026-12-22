//! Closing the window with a stencil open for editing or a master window that has unsaved changes: the window asks about each one as it asks about the drawing. File > Open
//! keeps the stencils that are open for editing, and asks about the master windows of the drawing it replaces.

mod replacing;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::prefs::{DesktopStore, MemoryStore, MyShapesName, MyShapesStore};
use diacraft_ui_egui::{Delivered, DocumentOpens, FileHost, FilePicker, SavePicker, SaveRequest};
use egui::{ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window_with, key, key_without_waiting};
use crate::files::saving::ctrl;
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, click, commands, run_command, working};

/// The words of a card that is up because a file is to be opened.
const OPEN_WORDS: &str = "The file you chose replaces this drawing. Changes that are not saved will be lost.";

/// The requests the Save dialog was asked.
type Asked = Arc<Mutex<Vec<SaveRequest>>>;

/// A window whose Save dialog answers `dir/<the name it was asked to start with>`, and is closed with no answer when there is no `dir`.
fn window(dir: Option<PathBuf>, asked: &Asked) -> Window {
    let asked = Arc::clone(asked);
    let picker: SavePicker = Arc::new(move |request: SaveRequest| {
        let answer = dir.as_ref().map(|dir| dir.join(&request.name));
        asked.lock().unwrap().push(request);
        answer
    });
    edit_window_with([1280.0, 900.0], |app| app.with_save_picker(picker))
}

/// A window whose Save dialog answers `path`, whatever it is asked.
fn window_answering(path: PathBuf) -> Window {
    let picker: SavePicker = Arc::new(move |_| Some(path.clone()));
    edit_window_with([1280.0, 900.0], |app| app.with_save_picker(picker))
}

/// A new stencil, open for editing, with nothing in it: it has no unsaved changes. → its id.
fn new_stencil(w: &mut Window) -> String {
    let made = w.state_mut().execute("stencil.new", &json!({})).unwrap();
    w.rest();
    made["id"].as_str().expect("the id of the new stencil").to_owned()
}

/// A new stencil with one master, so that it has unsaved changes. → its id.
fn unsaved_stencil(w: &mut Window) -> String {
    let id = new_stencil(w);
    run_command(w, "master.new", json!({"stencil": id}));
    assert!(stencil_unsaved(w, &id), "a master added is a change");
    id
}

/// Whether `document.list` says the stencil `id` has unsaved changes; `false` when it is not open for editing.
fn stencil_unsaved(w: &mut Window, id: &str) -> bool {
    let listed = w.state_mut().execute("document.list", &json!({})).unwrap();
    let wanted = format!("stencil:{id}");
    listed["documents"].as_array().unwrap().iter().any(|d| d["id"] == Value::String(wanted.clone()) && d["unsaved"] == true)
}

/// The masters of the stencil file at `path`, read by a fresh session.
fn masters_in(path: &Path) -> usize {
    let mut other = Session::new();
    other.execute("file.new", &json!({})).unwrap();
    let opened = other.execute("stencil.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    opened["masters"].as_array().map_or(0, Vec::len)
}

/// The window's close button, as the desktop tells the window: one frame. → the commands that frame sent.
fn ask_to_close(w: &mut Window) -> Vec<ViewportCommand> {
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.step();
    let sent = commands(w);
    w.rest();
    sent
}

/// Presses the button `name`, and runs the window until its threads have answered. → every command the frames sent.
fn press_to_the_end(w: &mut Window, name: &str) -> Vec<ViewportCommand> {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    let mut sent = click(w, at);
    for _ in 0..4 {
        w.step();
        sent.extend(commands(w));
    }
    for _ in 0..5000 {
        if !working(w) {
            break;
        }
        w.step();
        sent.extend(commands(w));
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    for _ in 0..4 {
        w.step();
        sent.extend(commands(w));
    }
    w.rest();
    sent
}

fn closes(sent: &[ViewportCommand]) -> bool {
    sent.contains(&ViewportCommand::Close)
}

fn heading(w: &Window, name: &str) {
    w.get_by_label(&format!("Do you want to save changes to {name}?"));
}

#[test]
fn closing_the_window_asks_about_an_unsaved_stencil_and_cancel_keeps_the_window_and_the_stencil() {
    let asked = Asked::default();
    let mut w = window(None, &asked);
    let id = unsaved_stencil(&mut w);
    let sent = ask_to_close(&mut w);
    assert!(sent.contains(&ViewportCommand::CancelClose), "the close is held back: {sent:?}");
    assert!(w.state().prompt_open());
    heading(&w, "Stencil1");
    assert!(!closes(&press_to_the_end(&mut w, "prompt.cancel")), "Cancel keeps the window");
    assert!(!w.state().prompt_open());
    assert!(stencil_unsaved(&mut w, &id), "and the stencil, with its changes");
    assert!(asked.lock().unwrap().is_empty());
}

#[test]
fn escape_is_cancel_on_the_question_about_a_stencil() {
    let mut w = window(None, &Asked::default());
    let id = unsaved_stencil(&mut w);
    let sent = ask_to_close(&mut w);
    assert!(sent.contains(&ViewportCommand::CancelClose), "the close is held back: {sent:?}");
    heading(&w, "Stencil1");
    key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!w.state().prompt_open());
    assert!(stencil_unsaved(&mut w, &id));
}

#[test]
fn dont_save_closes_the_window_and_writes_nothing() {
    let dir = TempDir::new("stencil-dont-save");
    let asked = Asked::default();
    let mut w = window(Some(dir.path().to_path_buf()), &asked);
    let id = unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    let sent = press_to_the_end(&mut w, "prompt.dont_save");
    assert!(closes(&sent), "the window closes: {sent:?}");
    assert!(stencil_unsaved(&mut w, &id), "nothing was saved");
    assert!(asked.lock().unwrap().is_empty());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn save_of_a_new_stencil_asks_for_a_file_of_a_stencil_type_and_then_closes() {
    let dir = TempDir::new("stencil-save-new");
    let asked = Asked::default();
    let mut w = window(Some(dir.path().to_path_buf()), &asked);
    let id = unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    let sent = press_to_the_end(&mut w, "prompt.save");
    assert!(closes(&sent), "the window closes once the stencil is saved: {sent:?}");
    let requests = asked.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].name, "Stencil1.diacraft-stencil");
    assert_eq!(requests[0].kinds.iter().map(|k| k.extension).collect::<Vec<_>>(), ["diacraft-stencil", "vssx", "vssm"]);
    drop(requests);
    assert!(!stencil_unsaved(&mut w, &id));
    assert_eq!(masters_in(&dir.file("Stencil1.diacraft-stencil")), 1);
}

#[test]
fn a_cancelled_save_dialog_keeps_the_window_and_the_stencil() {
    let asked = Asked::default();
    let mut w = window(None, &asked);
    let id = unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    let sent = press_to_the_end(&mut w, "prompt.save");
    assert!(!closes(&sent), "the window stays: {sent:?}");
    assert_eq!(asked.lock().unwrap().len(), 1);
    assert!(stencil_unsaved(&mut w, &id));
    assert!(!w.state().prompt_open(), "and the close is called off");
}

#[test]
fn save_of_a_stencil_with_a_file_writes_it_there_with_no_dialog() {
    let dir = TempDir::new("stencil-save-file");
    let target = dir.file("Pipes.diacraft-stencil");
    let asked = Asked::default();
    let mut w = window(None, &asked);
    let id = unsaved_stencil(&mut w);
    run_command(&mut w, "stencil.save_as", json!({"stencil": id, "path": target.to_str().unwrap()}));
    run_command(&mut w, "master.new", json!({"stencil": id}));
    ask_to_close(&mut w);
    heading(&w, "Pipes");
    let sent = press_to_the_end(&mut w, "prompt.save");
    assert!(closes(&sent), "{sent:?}");
    assert!(asked.lock().unwrap().is_empty(), "it has a file: no dialog");
    assert_eq!(masters_in(&target), 2);
}

#[test]
fn the_drawing_is_asked_about_first_and_then_each_unsaved_stencil() {
    let asked = Asked::default();
    let mut w = window(None, &asked);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let one = unsaved_stencil(&mut w);
    let two = unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    heading(&w, "Drawing1");
    assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")), "not until the stencils are answered");
    heading(&w, "Stencil1");
    assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")));
    heading(&w, "Stencil2");
    assert!(!closes(&press_to_the_end(&mut w, "prompt.cancel")), "Cancel keeps the window");
    assert!(!w.state().prompt_open());
    assert!(w.state().is_dirty() && stencil_unsaved(&mut w, &one) && stencil_unsaved(&mut w, &two), "nothing was thrown away");
    // Asked again, the answers of the close that was cancelled are forgotten.
    ask_to_close(&mut w);
    heading(&w, "Drawing1");
    press_to_the_end(&mut w, "prompt.dont_save");
    press_to_the_end(&mut w, "prompt.dont_save");
    assert!(closes(&press_to_the_end(&mut w, "prompt.dont_save")));
}

#[test]
fn save_goes_on_from_the_drawing_to_the_stencil() {
    let dir = TempDir::new("stencil-save-both");
    let asked = Asked::default();
    let mut w = window(Some(dir.path().to_path_buf()), &asked);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    heading(&w, "Drawing1");
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")), "the stencil is asked about next");
    heading(&w, "Stencil1");
    assert!(closes(&press_to_the_end(&mut w, "prompt.save")));
    let names: Vec<String> = asked.lock().unwrap().iter().map(|r| r.name.clone()).collect();
    assert_eq!(names, ["Drawing1.diacraft", "Stencil1.diacraft-stencil"]);
    assert!(dir.file("Drawing1.diacraft").exists() && dir.file("Stencil1.diacraft-stencil").exists());
}

/// A stencil file that something else changed on the disk is asked about, as the drawing's own file is, before it is overwritten.
#[test]
fn a_changed_stencil_file_is_asked_about_before_it_is_overwritten() {
    let dir = TempDir::new("stencil-changed");
    let target = dir.file("Pipes.diacraft-stencil");
    let mut w = window(None, &Asked::default());
    let id = unsaved_stencil(&mut w);
    run_command(&mut w, "stencil.save_as", json!({"stencil": id, "path": target.to_str().unwrap()}));
    run_command(&mut w, "master.new", json!({"stencil": id}));
    std::fs::write(&target, b"changed by something else").unwrap();

    ask_to_close(&mut w);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")));
    assert!(w.state().changed_prompt_open(), "the save met the changed file");
    w.get_by_label("Pipes.diacraft-stencil has changed on the disk.");
    assert!(!closes(&press_to_the_end(&mut w, "changed.cancel")));
    assert!(stencil_unsaved(&mut w, &id));
    assert_eq!(std::fs::read(&target).unwrap(), b"changed by something else");

    ask_to_close(&mut w);
    press_to_the_end(&mut w, "prompt.save");
    assert!(w.state().changed_prompt_open());
    assert!(closes(&press_to_the_end(&mut w, "changed.overwrite")));
    assert_eq!(masters_in(&target), 2);
}

/// A name the dialog returned with no file type gets the stencil's own type, and a file that is there under that name is asked about.
#[test]
fn a_stencil_name_with_no_type_gets_the_stencil_type() {
    let dir = TempDir::new("stencil-no-type");
    let there = dir.file("Pipes.diacraft-stencil");
    std::fs::write(&there, b"kept until replaced").unwrap();
    let mut w = window_answering(dir.file("Pipes"));
    unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")));
    assert!(w.state().replace_prompt_open(), "the person is asked");
    assert_eq!(std::fs::read(&there).unwrap(), b"kept until replaced");
    assert!(closes(&press_to_the_end(&mut w, "replace.replace")));
    assert_eq!(masters_in(&there), 1);
}

#[test]
fn a_stencil_that_cannot_be_saved_keeps_the_window_and_says_why() {
    let dir = TempDir::new("stencil-refused");
    let mut w = window_answering(dir.file("Pipes.txt"));
    let id = unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")));
    let said = w.state().open_error().expect("the refusal is shown").to_owned();
    assert!(said.contains("Stencil1 was not saved"), "{said}");
    assert!(stencil_unsaved(&mut w, &id));
}

/// A Don't Save said to a drawing that a program has replaced since counts for no other: the changes of the drawing that took its place are asked about before the window closes.
#[test]
fn a_dont_save_of_a_replaced_drawing_does_not_discard_the_one_that_replaced_it() {
    let asked = Asked::default();
    let mut w = window(None, &asked);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    heading(&w, "Drawing1");
    press_to_the_end(&mut w, "prompt.dont_save");
    heading(&w, "Stencil1");
    run_command(&mut w, "file.new", json!({}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")), "the drawing that took the place of the old one was let go without a question");
    heading(&w, "Drawing2");
}

/// A new drawing leaves the stencils open, so nothing is asked about them.
#[test]
fn a_new_drawing_does_not_ask_about_a_stencil_which_stays() {
    let mut w = window(None, &Asked::default());
    let id = unsaved_stencil(&mut w);
    key(&mut w, egui::Key::N, ctrl());
    assert!(!w.state().prompt_open());
    assert!(stencil_unsaved(&mut w, &id), "the stencil is as it was");
}

#[test]
fn a_stencil_with_no_changes_is_not_asked_about() {
    let mut w = window(None, &Asked::default());
    new_stencil(&mut w);
    let sent = ask_to_close(&mut w);
    assert!(!sent.contains(&ViewportCommand::CancelClose), "{sent:?}");
    assert!(!w.state().prompt_open());
}

#[test]
fn the_save_dialog_of_a_new_stencil_starts_in_the_my_shapes_folder() {
    let dir = TempDir::new("stencil-my-shapes-folder");
    let asked = Asked::default();
    let picker: SavePicker = {
        let asked = Arc::clone(&asked);
        Arc::new(move |request| {
            asked.lock().unwrap().push(request);
            None
        })
    };
    let store: Arc<dyn MyShapesStore> = Arc::new(DesktopStore::new(dir.path().to_path_buf()));
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_save_picker(picker).with_my_shapes_store(store));
    unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    press_to_the_end(&mut w, "prompt.save");
    assert_eq!(asked.lock().unwrap()[0].directory.as_deref(), Some(dir.path()));
}

// ------------------------------------------------------------------------------------------------------------------------------ File > Open

/// A drawing with nothing in it, saved in `dir`. → its file.
fn saved_drawing(dir: &TempDir) -> PathBuf {
    let path = dir.file("plan.vsdx");
    let mut other = Session::new();
    other.execute("file.new", &json!({})).unwrap();
    other.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    path
}

/// A stencil file at `path` with `masters` masters in it.
fn saved_stencil(path: &Path, masters: usize) {
    let mut other = Session::new();
    other.execute("file.new", &json!({})).unwrap();
    let id = other.execute("stencil.new", &json!({})).unwrap()["id"].clone();
    for _ in 0..masters {
        other.execute("master.new", &json!({"stencil": id})).unwrap();
    }
    other.execute("stencil.save_as", &json!({"stencil": id, "path": path.to_str().unwrap()})).unwrap();
}

/// Reads the drawing at `path` as File > Open does, and runs the window until it is in front.
fn open_drawing(w: &mut Window, path: &Path) {
    open_drawing_named(w, path, "plan.vsdx - DiaCraft");
}

/// [`open_drawing`], for a drawing whose window is titled `title`.
fn open_drawing_named(w: &mut Window, path: &Path, title: &str) {
    let ctx = w.ctx.clone();
    w.state_mut().open_path(&ctx, path.to_path_buf());
    for _ in 0..5000 {
        w.step();
        if !working(w) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    w.rest();
    assert_eq!(w.state().window_title(), title, "the drawing was read");
}

/// The entries of `stencil.list` for stencil files, as `(id, name, masters, editable)`.
fn listed_files(w: &mut Window) -> Vec<(String, String, usize, bool)> {
    let listed = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    let entries = listed["stencils"].as_array().unwrap().iter();
    entries
        .filter_map(|entry| {
            let id = entry["id"].as_str().filter(|id| id.starts_with("file-"))?;
            let masters = entry["masters"].as_array().map_or(0, Vec::len);
            Some((id.to_owned(), entry["name"].as_str().unwrap_or_default().to_owned(), masters, entry["editable"] == true))
        })
        .collect()
}

/// The ids of `document.list`.
fn document_ids(w: &mut Window) -> Vec<String> {
    let listed = w.state_mut().execute("document.list", &json!({})).unwrap();
    listed["documents"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap().to_owned()).collect()
}

/// **File > Open keeps a stencil that is open for editing**, as `file.open` does: with its changes, its id, and the master window of its master.
#[test]
fn an_open_keeps_a_new_stencil_open_for_editing_with_its_changes_and_its_master_window() {
    let dir = TempDir::new("open-keeps-new-stencil");
    let drawing = saved_drawing(&dir);
    let mut w = window(None, &Asked::default());
    let id = new_stencil(&mut w);
    let master = w.state_mut().execute("master.new", &json!({"stencil": id})).unwrap()["id"].clone();
    run_command(&mut w, "master.edit", json!({"stencil": id, "master": master}));
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));

    open_drawing(&mut w, &drawing);
    assert_eq!(document_ids(&mut w), ["drawing", &format!("stencil:{id}"), "master:1"]);
    assert!(stencil_unsaved(&mut w, &id), "its changes are unsaved still");
    assert_eq!(listed_files(&mut w), [(id.clone(), "Stencil1".to_owned(), 1, true)]);
    assert_ne!(new_stencil(&mut w), id, "the next stencil has an id of its own");
    assert_eq!(listed_files(&mut w)[1].1, "Stencil2", "and a title of its own");
    let sent = ask_to_close(&mut w);
    assert!(sent.contains(&ViewportCommand::CancelClose), "{sent:?}");
    heading(&w, "Stencil1");
}

/// A stencil file that is edited, one that is only read and has changed on the disk, and a new stencil: after File > Open each is listed once, under an id no other has, the edited ones
/// with their changes, and the one that was read as its file is now.
#[test]
fn an_open_keeps_the_stencils_open_for_editing_apart_from_the_files_it_reads_again() {
    let dir = TempDir::new("open-keeps-filed-stencils");
    let drawing = saved_drawing(&dir);
    let (mine, other) = (dir.file("Mine.diacraft-stencil"), dir.file("Other.diacraft-stencil"));
    saved_stencil(&mine, 1);
    saved_stencil(&other, 1);
    let mut w = window(None, &Asked::default());
    let new = unsaved_stencil(&mut w);
    run_command(&mut w, "shapes.openStencil", json!({"path": other.to_str().unwrap()}));
    run_command(&mut w, "shapes.openStencil", json!({"path": mine.to_str().unwrap()}));
    let filed = listed_files(&mut w).into_iter().find(|entry| entry.1 == "Mine").unwrap().0;
    run_command(&mut w, "stencil.edit", json!({"stencil": filed}));
    run_command(&mut w, "master.new", json!({"stencil": filed}));
    saved_stencil(&other, 3);

    open_drawing(&mut w, &drawing);
    let listed = listed_files(&mut w);
    let mut seen: Vec<(&str, usize, bool)> = listed.iter().map(|(_, name, masters, editable)| (name.as_str(), *masters, *editable)).collect();
    seen.sort_unstable();
    assert_eq!(seen, [("Mine", 2, true), ("Other", 3, false), ("Stencil1", 1, true)]);
    let mut ids: Vec<&str> = listed.iter().map(|entry| entry.0.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 3, "no id is given twice: {listed:?}");
    assert!(stencil_unsaved(&mut w, &new) && stencil_unsaved(&mut w, &filed));

    // The one that was edited is saved to its own file, as before the Open.
    ask_to_close(&mut w);
    heading(&w, "Stencil1");
    press_to_the_end(&mut w, "prompt.dont_save");
    heading(&w, "Mine");
    assert!(closes(&press_to_the_end(&mut w, "prompt.save")));
    assert_eq!(masters_in(&mine), 2);
}

// ------------------------------------------------------------------------------------------------------------------------------ master windows

/// Draws a rectangle in the master window that is in front.
fn draw_a_box(w: &mut Window) {
    run_command(w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}));
}

/// A new master of the drawing (`stencil` left out) or of a stencil. → its id and its name.
fn new_master(w: &mut Window, stencil: Option<&str>) -> (Value, String) {
    let params = stencil.map_or_else(|| json!({}), |id| json!({"stencil": id}));
    let made = w.state_mut().execute("master.new", &params).unwrap();
    w.rest();
    (made["id"].clone(), made["name"].as_str().unwrap().to_owned())
}

/// The shapes of the master `master` of the drawing or of a stencil, as a window of it lists them; the window is closed again.
fn shapes_of_master(w: &mut Window, stencil: Option<&str>, master: &Value) -> usize {
    let mut params = json!({"master": master});
    if let Some(id) = stencil {
        params["stencil"] = json!(id);
    }
    let window = w.state_mut().execute("master.edit", &params).unwrap()["document"].clone();
    let listed = w.state_mut().execute("master.parts", &json!({})).unwrap();
    w.state_mut().execute("master.close", &json!({"document": window, "update": false})).unwrap();
    w.rest();
    listed["shapes"].as_array().map_or(0, Vec::len)
}

/// A drawing with a file and no unsaved changes, and behind it a window of one of its masters in which a box was drawn. → the drawing's file, the master's id and the window's name.
fn a_parked_master_window_with_changes(w: &mut Window, dir: &TempDir) -> (PathBuf, Value, String) {
    let (master, name) = new_master(w, None);
    let path = dir.file("plan.diacraft");
    run_command(w, "file.save_as", json!({"path": path.to_str().unwrap()}));
    run_command(w, "master.edit", json!({"master": master}));
    draw_a_box(w);
    run_command(w, "document.activate", json!({"document": "drawing"}));
    (path, master, format!("{name} (Document Stencil)"))
}

#[test]
fn closing_the_window_asks_about_a_master_window_that_is_not_in_front() {
    let dir = TempDir::new("close-asks-master-window");
    let mut w = window(None, &Asked::default());
    let (_, _, title) = a_parked_master_window_with_changes(&mut w, &dir);
    let sent = ask_to_close(&mut w);
    assert!(sent.contains(&ViewportCommand::CancelClose), "the close is held back: {sent:?}");
    heading(&w, &title);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.cancel")), "Cancel keeps the window");
    assert_eq!(document_ids(&mut w), ["drawing", "master:1"], "and the master window");
}

#[test]
fn save_puts_the_changes_of_a_master_window_into_the_master_and_then_asks_about_the_drawing() {
    let dir = TempDir::new("close-saves-master-window");
    let mut w = window(None, &Asked::default());
    let (path, master, title) = a_parked_master_window_with_changes(&mut w, &dir);
    ask_to_close(&mut w);
    heading(&w, &title);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")), "the drawing has the change now, and is asked about");
    assert_eq!(document_ids(&mut w), ["drawing"], "the window is closed");
    heading(&w, "plan.diacraft");
    assert!(closes(&press_to_the_end(&mut w, "prompt.save")));
    let mut other = window(None, &Asked::default());
    open_drawing_named(&mut other, &path, "plan.diacraft - DiaCraft");
    assert_eq!(shapes_of_master(&mut other, None, &master), 1, "the box is in the saved master");
}

/// A Don't Save is kept until the close is asked for again, so that Cancel at a later question loses nothing.
#[test]
fn dont_save_of_a_master_window_keeps_it_until_the_window_closes() {
    let dir = TempDir::new("close-discards-master-window");
    let mut w = window(None, &Asked::default());
    let (_, _, title) = a_parked_master_window_with_changes(&mut w, &dir);
    new_master(&mut w, None);
    ask_to_close(&mut w);
    heading(&w, &title);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")), "the drawing is asked about too");
    heading(&w, "plan.diacraft");
    press_to_the_end(&mut w, "prompt.cancel");
    assert_eq!(document_ids(&mut w), ["drawing", "master:1"], "the window is as it was");
    ask_to_close(&mut w);
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert!(closes(&press_to_the_end(&mut w, "prompt.dont_save")));
}

#[test]
fn save_of_a_master_window_of_a_stencil_updates_the_stencil_which_is_then_asked_about() {
    let dir = TempDir::new("close-master-of-stencil");
    let file = dir.file("Mine.diacraft-stencil");
    let mut w = window(None, &Asked::default());
    let id = new_stencil(&mut w);
    let (master, name) = new_master(&mut w, Some(&id));
    run_command(&mut w, "stencil.save_as", json!({"stencil": id, "path": file.to_str().unwrap()}));
    run_command(&mut w, "master.edit", json!({"stencil": id, "master": master}));
    draw_a_box(&mut w);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    ask_to_close(&mut w);
    heading(&w, &format!("{name} (Mine)"));
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")));
    heading(&w, "Mine");
    assert!(closes(&press_to_the_end(&mut w, "prompt.save")));
    let mut other = window(None, &Asked::default());
    let read = other.state_mut().execute("stencil.open", &json!({"path": file.to_str().unwrap()})).unwrap()["id"].as_str().unwrap().to_owned();
    run_command(&mut other, "stencil.edit", json!({"stencil": read}));
    assert_eq!(shapes_of_master(&mut other, Some(&read), &master), 1, "the box is in the saved stencil");
}

/// The window in front stays with the drawing's question, which refuses Save over its changes; one behind it is asked about first, by its own name.
#[test]
fn a_master_window_behind_the_one_in_front_is_asked_about_first() {
    let dir = TempDir::new("close-two-master-windows");
    let mut w = window(None, &Asked::default());
    let (_, _, title) = a_parked_master_window_with_changes(&mut w, &dir);
    let (second, _) = new_master(&mut w, None);
    run_command(&mut w, "master.edit", json!({"master": second}));
    draw_a_box(&mut w);
    ask_to_close(&mut w);
    heading(&w, &title);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")));
    heading(&w, "plan.diacraft");
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")), "the window in front has changes that the drawing's Save would lose");
    assert!(w.state().notice().is_some_and(|words| words.contains("master window")), "{:?}", w.state().notice());
}

// ------------------------------------------------------------------------------------------------------------------------------ File > Open and master windows

/// A window whose Open dialog answers `path`.
fn window_opening(path: PathBuf) -> Window {
    let picker: FilePicker = Arc::new(move || Some(path.clone()));
    edit_window_with([1280.0, 900.0], |app| app.with_file_picker(picker))
}

/// Ctrl+F12, the dialog of File > Open, and the window runs until what follows its answer is done.
fn open_by_the_dialog(w: &mut Window) {
    key_without_waiting(w, egui::Key::F12, ctrl());
    w.rest();
}

/// The shapes of the master `master` in the drawing file at `path`, read by a window of its own.
fn shapes_in_the_file(path: &Path, master: &Value) -> usize {
    let mut other = window(None, &Asked::default());
    open_drawing_named(&mut other, path, "plan.diacraft - DiaCraft");
    shapes_of_master(&mut other, None, master)
}

#[test]
fn an_open_asks_about_a_master_window_of_the_drawing_and_cancel_keeps_everything() {
    let dir = TempDir::new("open-asks-master-window");
    let mut w = window_opening(saved_drawing(&dir));
    let (_, _, title) = a_parked_master_window_with_changes(&mut w, &dir);
    open_by_the_dialog(&mut w);
    assert!(w.state().prompt_open(), "the changes of the master window would be lost");
    heading(&w, &title);
    w.get_by_label(OPEN_WORDS);
    press_to_the_end(&mut w, "prompt.cancel");
    assert!(!w.state().prompt_open());
    assert_eq!(w.state().window_title(), "plan.diacraft - DiaCraft");
    assert_eq!(document_ids(&mut w), ["drawing", "master:1"]);
}

#[test]
fn dont_save_of_a_master_window_opens_the_file_and_leaves_the_master_as_it_was() {
    let dir = TempDir::new("open-discards-master-window");
    let mut w = window_opening(saved_drawing(&dir));
    let (path, master, title) = a_parked_master_window_with_changes(&mut w, &dir);
    open_by_the_dialog(&mut w);
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert!(!w.state().prompt_open(), "the drawing has no changes");
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft");
    assert_eq!(document_ids(&mut w), ["drawing"]);
    assert_eq!(shapes_in_the_file(&path, &master), 0);
}

#[test]
fn save_of_a_master_window_updates_the_master_and_asks_about_the_drawing_before_the_open() {
    let dir = TempDir::new("open-saves-master-window");
    let mut w = window_opening(saved_drawing(&dir));
    let (path, master, title) = a_parked_master_window_with_changes(&mut w, &dir);
    open_by_the_dialog(&mut w);
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.save");
    assert_eq!(w.state().window_title(), "*plan.diacraft - DiaCraft", "the drawing has the change now");
    heading(&w, "plan.diacraft");
    w.get_by_label(OPEN_WORDS);
    press_to_the_end(&mut w, "prompt.save");
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft");
    assert_eq!(shapes_in_the_file(&path, &master), 1, "the box is in the saved master");
}

/// An answer is for the one Open it was given to: after a Cancel, the next Open asks about the same window again.
#[test]
fn an_open_after_a_cancelled_one_asks_about_the_master_window_again() {
    let dir = TempDir::new("open-asks-again");
    let mut w = window_opening(saved_drawing(&dir));
    let (_, _, title) = a_parked_master_window_with_changes(&mut w, &dir);
    new_master(&mut w, None);
    open_by_the_dialog(&mut w);
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    heading(&w, "plan.diacraft");
    press_to_the_end(&mut w, "prompt.cancel");
    open_by_the_dialog(&mut w);
    heading(&w, &title);
}

#[test]
fn dont_save_of_the_drawing_is_not_kept_for_the_next_open() {
    let dir = TempDir::new("open-forgets-dont-save");
    let mut w = window_opening(saved_drawing(&dir));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    open_by_the_dialog(&mut w);
    heading(&w, "Drawing1");
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft");
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    open_by_the_dialog(&mut w);
    assert!(w.state().prompt_open());
    heading(&w, "plan.vsdx");
}

/// A master window of the drawing that is in front is asked about by its own name, as one behind it is.
#[test]
fn an_open_asks_about_the_master_window_in_front() {
    let dir = TempDir::new("open-asks-front-window");
    let mut w = window_opening(saved_drawing(&dir));
    let (path, master, title) = a_parked_master_window_with_changes(&mut w, &dir);
    run_command(&mut w, "document.activate", json!({"document": "master:1"}));
    open_by_the_dialog(&mut w);
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert!(!w.state().prompt_open(), "the drawing has no changes");
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft");
    assert_eq!(shapes_in_the_file(&path, &master), 0);
}

#[test]
fn a_drawing_dropped_on_the_window_asks_about_a_master_window_of_the_drawing() {
    let dir = TempDir::new("drop-asks-master-window");
    let opens = DocumentOpens::default();
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_document_opens(opens.clone(), &egui::Context::default()));
    let (_, _, title) = a_parked_master_window_with_changes(&mut w, &dir);
    opens.push_dropped(&saved_drawing(&dir));
    w.step();
    w.rest();
    assert!(w.state().prompt_open(), "the changes of the master window would be lost");
    heading(&w, &title);
    press_to_the_end(&mut w, "prompt.cancel");
    assert_eq!(w.state().window_title(), "plan.diacraft - DiaCraft");
    assert_eq!(document_ids(&mut w), ["drawing", "master:1"]);
}

#[test]
fn open_a_copy_asks_about_a_master_window_of_the_drawing() {
    let dir = TempDir::new("copy-asks-master-window");
    let mut w = window(None, &Asked::default());
    let (_, _, title) = a_parked_master_window_with_changes(&mut w, &dir);
    let ctx = w.ctx.clone();
    w.state_mut().open_copy(&ctx, &saved_drawing(&dir)).unwrap();
    w.rest();
    assert!(w.state().prompt_open(), "the changes of the master window would be lost");
    heading(&w, &title);
    w.get_by_label("A copy of the file you chose replaces this drawing. Changes that are not saved will be lost.");
}

/// A new stencil with a file and, in front, a window of its master with a box that is not in the master. → the stencil's id.
fn a_stencils_master_window_in_front(w: &mut Window, dir: &TempDir) -> String {
    let id = new_stencil(w);
    let (master, _) = new_master(w, Some(&id));
    let file = dir.file("Mine.diacraft-stencil");
    run_command(w, "stencil.save_as", json!({"stencil": id, "path": file.to_str().unwrap()}));
    run_command(w, "master.edit", json!({"stencil": id, "master": master}));
    draw_a_box(w);
    id
}

#[test]
fn an_open_does_not_ask_about_a_master_window_of_a_stencil_which_stays_open() {
    let dir = TempDir::new("open-keeps-stencil-window");
    let mut w = window_opening(saved_drawing(&dir));
    let id = a_stencils_master_window_in_front(&mut w, &dir);
    open_by_the_dialog(&mut w);
    assert!(!w.state().prompt_open(), "nothing is lost: the stencil and its window stay");
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft");
    assert_eq!(document_ids(&mut w), ["drawing", &format!("stencil:{id}"), "master:1"]);
}

#[test]
fn save_of_the_drawing_before_an_open_goes_past_a_stencils_master_window_in_front() {
    let dir = TempDir::new("open-saves-past-stencil-window");
    let mut w = window_opening(saved_drawing(&dir));
    let path = dir.file("plan.diacraft");
    run_command(&mut w, "file.save_as", json!({"path": path.to_str().unwrap()}));
    let (added, _) = new_master(&mut w, None);
    let id = a_stencils_master_window_in_front(&mut w, &dir);
    open_by_the_dialog(&mut w);
    heading(&w, "plan.diacraft");
    press_to_the_end(&mut w, "prompt.save");
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft");
    assert_eq!(document_ids(&mut w), ["drawing", &format!("stencil:{id}"), "master:1"]);
    assert_eq!(shapes_in_the_file(&path, &added), 0, "the drawing was written with its new master");
}

// ------------------------------------------------------------------------------------------------------------------------------ the browser

/// A window in a page: files go through `page`, and the file system is the engine's memory.
fn browser_window(page: &Arc<Page>, store: &Arc<MemoryStore>) -> Window {
    let host: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    let store: Arc<dyn MyShapesStore> = Arc::clone(store) as Arc<dyn MyShapesStore>;
    edit_window_with([1280.0, 900.0], |app| app.with_file_host(host).with_my_shapes_store(store))
}

/// A page whose answer to a hand-over waits for [`answer_delivery`].
fn delaying_page() -> Arc<Page> {
    let mut page = Page::new();
    Arc::get_mut(&mut page).expect("a new page has one holder").delay_delivery = true;
    page
}

/// The browser's answer to the oldest hand-over that is waiting.
fn answer_delivery(page: &Page, answer: Result<Delivered, String>) {
    let waiting = page.delivery_answers.lock().unwrap().pop_front().expect("a hand-over is waiting");
    waiting.send(answer).unwrap();
}

#[test]
fn in_a_browser_save_downloads_the_stencil_and_then_closes() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = browser_window(&page, &Arc::default());
    let id = unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")), "the name is asked first");
    w.get_by_label("Save the stencil");
    let sent = press_to_the_end(&mut w, "name_card.save");
    assert!(closes(&sent), "{sent:?}");
    assert_eq!(page.delivered_names(), ["Stencil1.diacraft-stencil"]);
    assert!(!stencil_unsaved(&mut w, &id));
    assert!(w.state().notice().is_some_and(|n| n.contains("Stencil1") && n.contains("downloaded")), "{:?}", w.state().notice());
}

#[test]
fn a_download_that_fails_keeps_the_stencil_unsaved_and_the_window_open() {
    let _memory = Memory::on();
    let page = delaying_page();
    let mut w = browser_window(&page, &Arc::default());
    unsaved_stencil(&mut w);
    ask_to_close(&mut w);
    press_to_the_end(&mut w, "prompt.save");
    let sent = press_to_the_end(&mut w, "name_card.save");
    assert!(!closes(&sent), "not before the browser says it has the file: {sent:?}");
    answer_delivery(&page, Err("there is no room.".to_owned()));
    w.rest();
    let said = w.state().open_error().expect("the failure is shown").to_owned();
    assert!(said.contains("could not be handed over") && said.contains("stencil"), "{said}");
    assert!(!closes(&commands(&w)));
    // The engine has written it, and the browser has no file of it: closing still asks, and Save downloads it.
    ask_to_close(&mut w);
    heading(&w, "Stencil1");
    press_to_the_end(&mut w, "prompt.save");
    assert!(!w.state().name_card_open(), "it has a file now: the name is not asked again");
    assert_eq!(page.delivered_names(), ["Stencil1.diacraft-stencil", "Stencil1.diacraft-stencil"]);
    answer_delivery(&page, Ok(Delivered::Downloaded));
    let mut sent = Vec::new();
    for _ in 0..4 {
        w.step();
        sent.extend(commands(&w));
    }
    assert!(closes(&sent), "{sent:?}");
}

#[test]
fn a_stencil_of_my_shapes_is_written_back_to_my_shapes_with_no_download() {
    let _memory = Memory::on();
    let page = Page::new();
    let store = Arc::new(MemoryStore::new());
    let mut w = browser_window(&page, &store);
    run_command(&mut w, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": ["rectangle"], "to": {"new": "Pipes"}}));
    let opened = w.state_mut().execute("stencil.open", &json!({"my_shapes": "Pipes.diacraft-stencil"})).unwrap();
    let id = opened["id"].as_str().unwrap().to_owned();
    run_command(&mut w, "stencil.edit", json!({"stencil": id}));
    run_command(&mut w, "master.new", json!({"stencil": id}));
    ask_to_close(&mut w);
    heading(&w, "Pipes");
    assert!(closes(&press_to_the_end(&mut w, "prompt.save")));
    assert!(page.delivered_names().is_empty(), "nothing is downloaded");
    let name = MyShapesName::parse("Pipes.diacraft-stencil").unwrap();
    let kept = store.read(&name, u64::MAX).unwrap().expect("the file is in My Shapes");
    assert!(!kept.is_empty() && !stencil_unsaved(&mut w, &id));
}
