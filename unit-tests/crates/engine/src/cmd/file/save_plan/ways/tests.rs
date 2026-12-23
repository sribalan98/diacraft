//! **A drawing one type of file refuses for its size is saved as a type the refusal names**: one test for each kind of file, with the room of that kind set small.

use std::path::Path;

use diacraft_mxfile::write_file::FileLimits;
use serde_json::{Value, json};

use crate::file::seams::{with_drawio_caps, with_scene_limits};
use crate::tally::io::{set_memory_override, set_space_override};
use crate::{Session, memfs};

/// The shapes of the drawing the tests save.
const SHAPES: u32 = 30;

/// Files in memory for this thread; when the test ends, even by a failure, they are gone and the room of a save is the program's.
struct Small;

impl Small {
    fn on() -> Small {
        memfs::use_on_this_thread(true);
        Small
    }
}

impl Drop for Small {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
        set_memory_override(None);
        set_space_override(None);
    }
}

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A new drawing of [`SHAPES`] rectangles.
fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    for n in 0..SHAPES {
        run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": f64::from(n % 10), "y": f64::from(n / 10) + 1.0 }));
    }
    s
}

/// The words of the refusal of the save `cmd`, which wrote no file at `path` and left the drawing as it was.
fn refused(s: &mut Session, cmd: &str, params: Value, path: &str) -> String {
    let (doc, dirty) = (s.document().cloned(), s.is_dirty());
    let words = s.execute(cmd, &params).expect_err("no room for this type").to_string();
    assert!(!memfs::contains(Path::new(path)), "{path}: nothing is written");
    assert_eq!((s.document(), s.is_dirty()), (doc.as_ref(), dirty), "{path}");
    words
}

/// Asserts that `words` begin with the type or types that take the drawing.
#[track_caller]
fn names(words: &str, types: &str) {
    let first = format!("the drawing is too large for this type of file, so save it as {types} (Save As): ");
    assert!(words.contains(&first), "{words}");
}

/// Saves the drawing as `path`, and reads every shape back from the file.
#[track_caller]
fn saves(s: &mut Session, path: &str) {
    run(s, "file.save_as", json!({ "path": path }));
    let bytes = memfs::take(Path::new(path)).expect("a file");
    memfs::put(Path::new(path), bytes, memfs::Keep::Once).unwrap();
    let mut read = Session::isolated();
    run(&mut read, "file.open", json!({ "path": path }));
    assert_eq!(read.document().unwrap().pages.get(0).unwrap().shapes.len(), SHAPES as usize, "{path}");
}

#[test]
fn a_drawing_too_large_for_a_vsdx_file_is_saved_as_a_diacraft_file() {
    let _small = Small::on();
    let mut s = drawing();
    run(&mut s, "file.save_as", json!({ "path": "/web/1/a.vsdx" }));
    memfs::clear();
    run(&mut s, "page.rename", json!({ "id": 1, "name": "Edited" }));
    set_space_override(Some(1 << 20));
    names(&refused(&mut s, "file.save", json!({}), "/web/1/a.vsdx"), "a .diacraft file");
    names(&refused(&mut s, "file.save_as", json!({ "path": "/web/1/b.vsdx" }), "/web/1/b.vsdx"), "a .diacraft file");
    saves(&mut s, "/web/1/a.diacraft");
}

#[test]
fn a_drawing_with_no_memory_for_a_diacraft_file_is_saved_as_a_vsdx_file() {
    let _small = Small::on();
    let mut s = drawing();
    run(&mut s, "file.save_as", json!({ "path": "/web/1/a.diacraft" }));
    memfs::clear();
    run(&mut s, "page.rename", json!({ "id": 1, "name": "Edited" }));
    let hold = s.budget().hold(diacraft_native::MAX_MEMORY);
    names(&refused(&mut s, "file.save", json!({}), "/web/1/a.diacraft"), "a .vsdx file");
    names(&refused(&mut s, "file.save_as", json!({ "path": "/web/1/b.diacraft" }), "/web/1/b.diacraft"), "a .vsdx file");
    saves(&mut s, "/web/1/a.vsdx");
    drop(hold);
}

#[test]
fn a_drawing_with_no_memory_for_an_odg_file_is_saved_as_either_type_the_refusal_names() {
    let _small = Small::on();
    for (named, path) in [("a .vsdx file", "/web/1/b.vsdx"), ("a .diacraft file", "/web/1/b.diacraft")] {
        let mut s = drawing();
        run(&mut s, "file.save_as", json!({ "path": "/web/1/a.odg" }));
        memfs::clear();
        run(&mut s, "page.rename", json!({ "id": 1, "name": "Edited" }));
        set_memory_override(Some(1));
        for (cmd, params, target) in [("file.save", json!({}), "/web/1/a.odg"), ("file.save_as", json!({ "path": "/web/1/c.odg" }), "/web/1/c.odg")] {
            let words = refused(&mut s, cmd, params, target);
            names(&words, "a .vsdx file or a .diacraft file");
            assert!(words.contains(named));
        }
        saves(&mut s, path);
        set_memory_override(None);
    }
}

#[test]
fn a_drawing_too_large_for_a_drawio_file_is_saved_as_either_type_the_refusal_names() {
    let _small = Small::on();
    for path in ["/web/1/b.vsdx", "/web/1/b.diacraft"] {
        let mut s = drawing();
        run(&mut s, "file.save_as", json!({ "path": "/web/1/a.drawio" }));
        memfs::clear();
        run(&mut s, "page.rename", json!({ "id": 1, "name": "Edited" }));
        with_drawio_caps(FileLimits { max_model_bytes: 20_000, ..FileLimits::default() }, || {
            for (cmd, params, target) in
                [("file.save", json!({}), "/web/1/a.drawio"), ("file.save_as", json!({ "path": "/web/1/c.drawio" }), "/web/1/c.drawio")]
            {
                names(&refused(&mut s, cmd, params, target), "a .vsdx file or a .diacraft file");
            }
            saves(&mut s, path);
        });
    }
}

#[test]
fn a_drawing_too_large_for_an_excalidraw_scene_is_saved_as_either_type_the_refusal_names() {
    let _small = Small::on();
    for path in ["/web/1/b.vsdx", "/web/1/b.diacraft"] {
        let mut s = drawing();
        run(&mut s, "file.save_as", json!({ "path": "/web/1/a.excalidraw" }));
        memfs::clear();
        run(&mut s, "page.rename", json!({ "id": 1, "name": "Edited" }));
        with_scene_limits(diacraft_scenejson::Limits { max_elements: 10, ..Default::default() }, || {
            for (cmd, params, target) in
                [("file.save", json!({}), "/web/1/a.excalidraw"), ("file.save_as", json!({ "path": "/web/1/c.excalidraw" }), "/web/1/c.excalidraw")]
            {
                names(&refused(&mut s, cmd, params, target), "a .vsdx file or a .diacraft file");
            }
            saves(&mut s, path);
        });
    }
}

/// The room in which the writer that makes a file from the drawing alone still makes it is less than a save into the file takes, which holds what the file reads as too.
#[test]
fn an_odg_that_diacraft_wrote_whole_is_written_whole_again_where_there_is_no_room_to_change_it() {
    let _small = Small::on();
    let mut s = drawing();
    run(&mut s, "file.save_as", json!({ "path": "/web/1/a.odg" }));
    memfs::clear();
    let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(&mut s, "shape.move", json!({ "ids": ids, "dx": 0.5, "dy": 0.0 }));
    let doc = std::sync::Arc::new(s.document().unwrap().clone());
    let made = |room: u64| {
        set_memory_override(Some(room));
        let saved = crate::odgfile::save::save_model("file.save", &s, &doc, diacraft_odg::Variant::Drawing, Default::default()).is_ok();
        set_memory_override(None);
        saved
    };
    let (mut refused, mut enough) = (0, 1 << 32);
    assert!(made(enough) && !made(refused));
    while enough - refused > 1 {
        let middle = refused + (enough - refused) / 2;
        if made(middle) { enough = middle } else { refused = middle }
    }
    set_memory_override(Some(enough));
    let answer = run(&mut s, "file.save", json!({}));
    set_memory_override(None);
    let first = answer["warnings"][0].as_str().unwrap_or_default();
    assert!(first.contains("so it was written whole from the drawing"), "{answer}");
    assert!(!s.is_dirty());
    let bytes = memfs::take(Path::new("/web/1/a.odg")).expect("a file");
    memfs::put(Path::new("/web/2/a.odg"), bytes, memfs::Keep::Once).unwrap();
    let mut read = Session::isolated();
    run(&mut read, "file.open", json!({ "path": "/web/2/a.odg" }));
    assert_eq!(read.document().unwrap().pages.get(0).unwrap().shapes.len(), SHAPES as usize);
}
