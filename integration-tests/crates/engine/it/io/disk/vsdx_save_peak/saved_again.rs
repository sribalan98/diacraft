//! **What a session keeps of the file it wrote, and the save after a save.** The model a save reads its file back as is what the next save compares the drawing with: it holds the drawing's own shapes
//! where the two are equal, so the session holds the drawing once and what differs, and the next save still finds, and writes, what changed since.
use diacraft_engine::Session;
use serde_json::json;

use super::vsdx_file;
use crate::support::odg_build::Dir;
use crate::support::sheet_files_world::changed_parts;

/// Moves the first shape of the page at `page` by `dx` inches.
fn move_first(s: &mut Session, page: usize, dx: f64) {
    let id = s.document().and_then(|doc| doc.pages.get(page)).and_then(|page| page.shapes.iter().next()).map(|shape| shape.id).expect("a shape");
    let page = s.document().and_then(|doc| doc.pages.get(page)).map(|page| page.id).expect("a page");
    s.execute("shape.move", &json!({ "page": page, "ids": [id], "dx": dx, "dy": 0.0 })).expect("an edit");
}

/// Where the first shape of the page at `page` stands.
fn first_x(s: &Session, page: usize) -> f64 {
    let doc = s.document().expect("a drawing");
    let page = doc.pages.get(page).expect("a page");
    let shape = page.shapes.iter().next().expect("a shape");
    diacraft_engine::draw::shape_frame(doc, page.id, shape.id).expect("a frame").pin_x
}

/// The drawing that the file at `path` reads as.
fn opened(path: &str) -> Session {
    let mut s = Session::new();
    s.execute("file.open", &json!({ "path": path })).expect("the file opens");
    s
}

#[test]
fn a_session_holds_a_drawing_it_saved_once_and_not_a_second_time_as_the_file_reads() {
    let dir = Dir::new();
    let mut s = opened(&vsdx_file(&dir, "a.vsdx", 600));
    move_first(&mut s, 0, 0.5);
    let before = s.model_held().expect("a figure");
    for name in ["b.vsdx", "c.vsdx"] {
        s.execute("file.save_as", &json!({ "path": dir.path(name) })).expect("a save");
        let after = s.model_held().expect("a figure");
        assert!(after < before + before / 20, "{name}: {before} bytes before the save and {after} after it");
    }
}

#[test]
fn the_save_after_a_save_writes_the_page_that_was_edited_and_no_other() {
    let dir = Dir::new();
    let path = vsdx_file(&dir, "a.vsdx", 60);
    let mut s = opened(&path);
    let at = [first_x(&s, 0), first_x(&s, 1)];
    move_first(&mut s, 0, 0.5);
    s.execute("file.save", &json!({})).expect("the first save");
    let first = dir.read("a.vsdx");
    move_first(&mut s, 1, 0.25);
    s.execute("file.save", &json!({})).expect("the second save");
    let (changed, removed, added) = changed_parts(&first, &dir.read("a.vsdx"));
    assert!(added.is_empty() && removed.is_empty(), "added {added:?}, removed {removed:?}");
    let pages: Vec<&String> = changed.iter().filter(|part| part.contains("/pages/page")).collect();
    assert_eq!(pages.len(), 1, "only the page of the second edit is written again: {changed:?}");
    assert!(pages.iter().all(|part| part.ends_with("page2.xml")), "{changed:?}");
    let read = opened(&path);
    let moved = [first_x(&read, 0) - at[0], first_x(&read, 1) - at[1]];
    assert!((moved[0] - 0.5).abs() < 1e-9 && (moved[1] - 0.25).abs() < 1e-9, "the file holds both edits: {moved:?}");
}

#[test]
fn a_new_drawing_saved_as_a_vsdx_is_held_once_and_its_next_save_writes_the_next_edit() {
    let dir = Dir::new();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).expect("a new drawing");
    for n in 0..40 {
        s.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": f64::from(n), "y": 3.0 })).expect("a shape");
    }
    let path = dir.path("new.vsdx");
    let before = s.model_held().expect("a figure");
    s.execute("file.save_as", &json!({ "path": path })).expect("a save");
    let held = s.model_held().expect("a figure");
    let alone = opened(&path).model_held().expect("a figure");
    assert!(held < before + alone / 2, "{before} bytes held before the save and {held} after it, and {alone} by a session that opened the file");
    let at = first_x(&s, 0);
    move_first(&mut s, 0, 0.75);
    s.execute("file.save", &json!({})).expect("the next save");
    let moved = first_x(&opened(&path), 0) - at;
    assert!((moved - 0.75).abs() < 1e-9, "the file holds the edit: {moved}");
}
