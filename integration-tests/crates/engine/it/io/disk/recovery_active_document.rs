//! The recovery copy of a drawing while a master window is the active document (a master window is opened by `master.edit` on the control channel or through MCP).
//!
//! The copy and the version a recovery worker compares are the drawing's, whichever document is active. Each test names the wrong result it catches.

use diacraft_doc::{Document, Owner};
use diacraft_engine::{Session, test_support::active_id};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::sheetview::sheet_cross_pages::session_of;
use crate::stencil::store::stencil_open::{Dir, num as page_num};
use crate::{blank_session, run};

/// A drawing with the master "Box" (ID 1) and one instance of it, 10, at (3, 5).
fn drawing() -> Session {
    let master = MasterBuilder::new()
        .name("Box")
        .shape(ShapeBuilder::new(1).cell("Width", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5").cell("FillForegnd", "2"));
    let instance = ShapeBuilder::new(10).master(1).cell("PinX", "3").cell("PinY", "5").inh("Width", Some("2")).inh("Height", Some("1"));
    session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build())
}

/// The same drawing saved to a file, so that it is clean and has a path.
fn saved_drawing(dir: &Dir) -> Session {
    let mut s = drawing();
    run(&mut s, "file.save_as", json!({ "path": dir.path("saved.diacraft") }));
    assert!(!s.is_dirty(), "a drawing just saved is clean");
    s
}

/// What a recovery copy of `s` holds, as the next start would open it: written, read back and installed in a session of its own.
fn copy_of(s: &Session, dir: &Dir) -> Document {
    let capture = s.recovery_capture().expect("a drawing with unsaved changes gives a copy");
    let path = dir.path("copy.diacraft");
    capture.write(std::path::Path::new(&path)).unwrap();
    let mut reopened = blank_session();
    reopened.accept_recovery(diacraft_engine::recovery::read(std::path::Path::new(&path)).unwrap()).unwrap();
    reopened.document().expect("the copy holds a drawing").clone()
}

/// A change inside the window of the master "Box".
fn change_in_the_window(s: &mut Session) {
    run(s, "master.edit", json!({"master": "Box"}));
    assert_eq!(active_id(s), "master:1", "the master window is the active document");
    run(s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "FillForegnd", "formula": "4"}));
}

/// V-G9. Unsaved changes in the drawing, then `master.edit`, then a change in the master window: the recovery copy holds the drawing with its changes, and the version it is compared with is the
/// drawing's. Catches a copy of the master's one page (the drawing's changes are in no copy) and a version that moves with the master window.
#[test]
fn the_copy_holds_the_drawing_with_its_changes_while_a_master_window_is_active() {
    let dir = Dir::new();
    let mut s = drawing();
    run(&mut s, "sheet.set_cell", json!({"id": 10, "page": 1, "cell": "PinX", "formula": "7"}));
    let version = s.drawing_version();
    change_in_the_window(&mut s);
    assert!(s.drawing_version().ptr_eq(&version), "the version is the drawing's: a change in the master window does not move it");
    assert!(!s.document_version().ptr_eq(&version), "while the active document's version, which a deferred open compares, is the window's");
    let copy = copy_of(&s, &dir);
    assert_eq!(page_num(&copy, 1, 10, "PinX"), 7.0, "the drawing's unsaved change is in the copy");
    assert!(copy.master(1).is_some(), "and the copy is of the drawing, which holds the master");
}

/// A drawing with no unsaved changes gives no copy, though the master window has some: the copy is of the drawing, and the master's changes are the window's own until Update. Catches a
/// copy of the master window (a clean drawing would be offered back as a one-page master).
#[test]
fn a_clean_drawing_gives_no_copy_though_the_master_window_has_changes() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    let version = s.drawing_version();
    assert!(s.recovery_capture().is_none(), "nothing to recover before the window");
    change_in_the_window(&mut s);
    assert!(s.is_dirty(), "the active document, the master window, has changes");
    assert!(!s.drawing_is_dirty(), "the drawing has none");
    assert!(s.recovery_capture().is_none(), "so no copy is made");
    assert!(s.drawing_version().ptr_eq(&version), "and the version is the drawing's");
}

/// A master window with no changes hides nothing: the drawing has unsaved changes and gives its copy. Catches a copy skipped because the active document is clean (the copy already written
/// would be retired by the window as the drawing of no changes).
#[test]
fn a_drawing_with_changes_gives_its_copy_though_the_master_window_has_none() {
    let dir = Dir::new();
    let mut s = drawing();
    run(&mut s, "sheet.set_cell", json!({"id": 10, "page": 1, "cell": "PinX", "formula": "7"}));
    run(&mut s, "master.edit", json!({"master": "Box"}));
    assert!(!s.is_dirty(), "the active document, the master window, has no changes");
    assert!(s.drawing_is_dirty(), "the drawing has");
    let copy = copy_of(&s, &dir);
    assert_eq!(page_num(&copy, 1, 10, "PinX"), 7.0);
}

/// The drawing's file and name are the drawing's while a master window is active: the copy says which file it came from. Catches a copy that says "never saved" for a drawing with a file.
#[test]
fn the_drawing_keeps_its_file_and_name_while_a_master_window_is_active() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    run(&mut s, "master.edit", json!({"master": "Box"}));
    assert!(s.path().is_none(), "a master window has no file of its own");
    let file = s.drawing_path().expect("the drawing has its file");
    assert_eq!(file.file_name().and_then(|name| name.to_str()), Some("saved.diacraft"));
    let drawing = s.drawing_document().expect("the drawing is open");
    assert!(drawing.find_shape(Owner::Page(1), 10).is_some(), "the drawing's document, not the master window's");
}
