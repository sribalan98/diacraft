//! **A stencil file the window opened is parsed once for the life of the window**: a drawing read from a file is a new session, and the stencils the window had open
//! are taken into it as the window's session holds them, the model shared and not read again. A file that has changed since it was read (its size or its modified time), is read again;
//! a file that is gone, or now outside the roots, is said as it was.
//!
//! Counted work, no time: how many times a stencil's bytes were parsed (`diacraft_engine::stencil::models_parsed`).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::stencil::models_parsed;
use diacraft_ui_egui::FilePicker;
use egui::Key;
use serde_json::json;

use crate::edit::text::editing::{edit_window_with, key};
use crate::files::saving::ctrl;
use crate::stencils::stencil_files::{many_masters, open_from_the_flyout, opened_ids, picker, write_stencil};
use crate::support::{Rest, TempDir, Window};

const CHILD: &str = "DIACRAFT_UI_FILE_REOPEN_CHILD";
const WIDE: [f32; 2] = [1280.0, 900.0];

/// The masters of the stencil the tests open: a model of some megabytes.
const MASTERS: u32 = 400;

/// Whether this is the process of its own the test `name` runs in; where it is not, runs it in one and fails if it fails. The count of parses and the memory the open stencils take are totals of
/// the process, which the other tests of this binary would move.
fn alone(name: &str) -> bool {
    if std::env::var(CHILD).is_ok_and(|child| child == name) {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("files::stencil_file_reopen::{name}"), "--nocapture", "--test-threads=1"])
        .env(CHILD, name)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && stdout.contains("1 passed"), "the child failed:\n{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
    // The counted work the child measured, shown where the test is run with its output (`--no-capture`).
    stdout.lines().filter(|line| line.starts_with("MEASURE")).for_each(|line| println!("{line}"));
    false
}

/// A drawing on the disk that names no built-in stencil, so that what the person opened is all that is listed after it is read.
fn write_drawing(dir: &TempDir) -> PathBuf {
    let drawing = dir.file("plan.vsdx");
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("stencil.close", &json!({"id": "basic"})).unwrap();
    s.execute("file.save_as", &json!({"path": drawing.to_str().unwrap()})).unwrap();
    drawing
}

/// A window with the stencil file `stencil` chosen by its dialog and the drawing `drawing` chosen by the Open dialog.
fn window_with(stencil: &Path, drawing: &Path) -> Window {
    edit_window_with(WIDE, |app| app.with_stencil_picker(picker(stencil.to_path_buf())).with_file_picker(picker(drawing.to_path_buf())))
}

/// Reads the drawing with Ctrl+F12 (the Open dialog's stand-in answers with it) and comes to rest.
fn read_the_drawing(w: &mut Window) {
    key(w, Key::F12, ctrl());
    w.rest();
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft", "the drawing was read");
}

/// **Parsed once, however many drawings are read.** The stencil the new session holds is the model the window held: the same allocation, parsed when the file was opened and not again.
#[test]
fn a_stencil_file_is_parsed_once_however_many_drawings_are_read() {
    if !alone("a_stencil_file_is_parsed_once_however_many_drawings_are_read") {
        return;
    }
    let dir = TempDir::new("stencil-reopen-once");
    let mine = dir.file("Mine.vssx");
    std::fs::write(&mine, many_masters(MASTERS)).unwrap();
    let drawing = write_drawing(&dir);
    let mut w = window_with(&mine, &drawing);
    let parsed = models_parsed();
    open_from_the_flyout(&mut w);
    assert_eq!(models_parsed() - parsed, 1, "opening the file parsed it once");
    let model = Arc::clone(w.state().session().stencils().get("file-1").expect("the window has the stencil open"));
    let cost = w.state().session().stencils().memory_bytes();
    let held = diacraft_engine::memory::held();

    for read in 1..=2 {
        read_the_drawing(&mut w);
        println!("\nMEASURE read={read} parses={} charged={}", models_parsed() - parsed, diacraft_engine::memory::held().saturating_sub(held));
        assert_eq!(opened_ids(&w), ["file-1"], "read {read}: the stencil is open in the new session");
        assert_eq!(models_parsed() - parsed, 1, "read {read}: the file was not parsed again");
        let now = w.state().session().stencils().get("file-1").expect("the stencil is open");
        assert!(Arc::ptr_eq(&model, now), "read {read}: the new session holds the model the window held");
        assert_eq!(w.state().tile_art(Some("file-1"), "1"), Some("outline"), "read {read}: its tiles are drawn from the master");
    }
    let charged = diacraft_engine::memory::held().saturating_sub(held);
    assert!(charged < cost / 8, "the model is still charged once: {charged} bytes more than before the reads, the model {cost}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// **A file that changed since it was read is read again**, by its size or by its modified time, and a file that did not change is not.
#[test]
fn a_stencil_file_that_changed_since_it_was_read_is_read_again_and_one_that_did_not_is_not() {
    if !alone("a_stencil_file_that_changed_since_it_was_read_is_read_again_and_one_that_did_not_is_not") {
        return;
    }
    let dir = TempDir::new("stencil-reopen-changed");
    let mine = write_stencil(&dir, "Mine.vssx");
    let drawing = write_drawing(&dir);
    let mut w = window_with(&mine, &drawing);
    let parsed = models_parsed();
    open_from_the_flyout(&mut w);
    let masters = |w: &Window| w.state().session().stencils().get("file-1").map_or(0, |s| s.master_count());
    assert_eq!((models_parsed() - parsed, masters(&w)), (1, 5));

    read_the_drawing(&mut w);
    assert_eq!(models_parsed() - parsed, 1, "unchanged: not parsed again");

    // Another size: a stencil of more masters stands in the file's place.
    std::fs::write(&mine, many_masters(7)).unwrap();
    read_the_drawing(&mut w);
    assert_eq!((models_parsed() - parsed, masters(&w)), (2, 7), "the file is another size: it is read again, and the new model is what is open");

    // The same bytes under another modified time: still a file that changed.
    let again = std::fs::read(&mine).unwrap();
    std::fs::write(&mine, &again).unwrap();
    let file = std::fs::OpenOptions::new().write(true).open(&mine).unwrap();
    file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(3_600)).unwrap();
    drop(file);
    read_the_drawing(&mut w);
    assert_eq!((models_parsed() - parsed, masters(&w)), (3, 7), "the modified time moved: it is read again");

    read_the_drawing(&mut w);
    assert_eq!(models_parsed() - parsed, 3, "and when nothing moved it is not");
    assert_eq!(opened_ids(&w), ["file-1"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// **A file that is gone is said as it was said, and nothing is parsed for it**; the one that is still there is taken as the window holds it.
#[test]
fn a_stencil_file_that_is_gone_is_said_and_the_other_is_taken_without_a_parse() {
    if !alone("a_stencil_file_that_is_gone_is_said_and_the_other_is_taken_without_a_parse") {
        return;
    }
    let dir = TempDir::new("stencil-reopen-gone");
    let (mine, other) = (write_stencil(&dir, "Mine.vssx"), write_stencil(&dir, "Other.vssx"));
    let drawing = write_drawing(&dir);
    let picks = Arc::new(std::sync::Mutex::new(vec![other.clone(), mine.clone()]));
    let stencil_picker: FilePicker = {
        let picks = Arc::clone(&picks);
        Arc::new(move || picks.lock().unwrap().pop())
    };
    let mut w = edit_window_with(WIDE, |app| app.with_stencil_picker(stencil_picker).with_file_picker(picker(drawing.clone())));
    let parsed = models_parsed();
    open_from_the_flyout(&mut w);
    open_from_the_flyout(&mut w);
    assert_eq!((opened_ids(&w), models_parsed() - parsed), (["file-1", "file-2"].map(str::to_owned).to_vec(), 2));

    std::fs::remove_file(&other).unwrap();
    read_the_drawing(&mut w);
    assert_eq!(opened_ids(&w), ["file-1"], "the stencil whose file is still there is open in the new session");
    assert_eq!(models_parsed() - parsed, 2, "and nothing was parsed for either");
    let notice = w.state().notice().unwrap_or("no notice").to_owned();
    assert!(notice.contains("Other.vssx") && notice.contains("was not found") && notice.contains("not opened again"), "{notice}");
    assert!(!notice.contains("Mine.vssx"), "only the one that was left out: {notice}");
    assert_eq!(w.state().ui_panics(), 0);
}
