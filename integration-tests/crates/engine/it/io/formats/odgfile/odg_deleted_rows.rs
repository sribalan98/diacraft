//! What a shape takes off its master stays off in an `.odg`: a connection point, a row of the outline, a whole section. The save writes what the shape shows, and the file opened again shows it.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::native_common::opened;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// `s` saved as `name` in `dir`, and the file opened in a session of its own: the answer of the save, and that session.
fn trip(s: &mut Session, dir: &Dir, name: &str) -> (Value, Session) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    (saved, opened(&dir.path(name)))
}

/// The rows of the section `Connection` that shape `id` of page 1 has, its master's among them.
fn connection_rows(s: &mut Session, id: u64) -> usize {
    let (mut from, mut found) = (0, 0);
    loop {
        let read = run(s, "sheet.read", json!({ "id": id, "page": 1, "from": from }));
        let lines = read["lines"].as_array().unwrap();
        let is_point = |line: &&Value| line["kind"] == "row" && line["section"] == "Connections" && line["cells"][0]["value"].is_number();
        found += lines.iter().filter(is_point).count();
        from += lines.len();
        if read["more"] != json!(true) {
            return found;
        }
    }
}

/// A connection point of its master that a shape has deleted stays deleted.
#[test]
fn a_connection_point_taken_off_an_instance_stays_off_in_an_odg() {
    let dir = Dir::new();
    let mut s = blank_session();
    let made = run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "basic", "master": "Rectangle", "x": 3.0, "y": 3.0 }));
    let id = made["id"].as_u64().unwrap();
    let whole = connection_rows(&mut s, id);
    run(&mut s, "sheet.delete_row", json!({ "id": id, "page": 1, "section": "Connections", "row": "1" }));
    assert_eq!(connection_rows(&mut s, id), whole - 1, "the session has one point fewer");
    let (saved, mut back) = trip(&mut s, &dir, "a.odg");
    assert_eq!(connection_rows(&mut back, id), whole - 1, "the file has it too, and the save says nothing: {}", saved["warnings"]);
}

/// A vertex taken off a stencil shape of an opened `.odg` is an edit the file can hold: its outline is said by a path of straight lines.
#[test]
fn a_vertex_taken_off_a_stencil_shape_of_an_opened_odg_is_saved() {
    let dir = Dir::new();
    let mut s = blank_session();
    let made = run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "basic", "master": "Rectangle", "x": 3.0, "y": 3.0 }));
    let (_, mut file) = trip(&mut s, &dir, "a.odg");
    run(&mut file, "shape.vertex_delete", json!({ "id": made["id"], "page": 1, "section": 0, "row": 2 }));
    let saved = file.execute("file.save", &json!({}));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
}
