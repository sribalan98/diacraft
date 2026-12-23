//! The properties DiaCraft writes for other programs are not properties a person gave the drawing: a list of the drawing's properties does not show them, and no other type of file gets them.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, part_of};
use crate::{blank_session, run};

/// `s` saved as `name` in `dir`, and the file opened in a session of its own: the answer of the save, and that session.
fn trip(s: &mut Session, dir: &Dir, name: &str) -> (Value, Session) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    (saved, opened(&dir.path(name)))
}

/// The two properties DiaCraft writes in a new `.vsdx` for other programs are not properties a person gave the drawing.
#[test]
fn a_new_vsdx_opens_with_no_custom_properties() {
    let dir = Dir::new();
    let mut s = blank_session();
    let (_, mut back) = trip(&mut s, &dir, "a.vsdx");
    assert_eq!(run(&mut back, "document.properties", json!({}))["custom"], json!([]));
}

/// Neither goes into the next file: not into the meta data of an `.odg`, not among the variables of a `.drawio`.
#[test]
fn a_new_vsdx_saved_as_another_type_takes_no_property_of_the_programs_with_it() {
    let dir = Dir::new();
    let mut s = blank_session();
    let (_, mut back) = trip(&mut s, &dir, "a.vsdx");
    run(&mut back, "file.save_as", json!({ "path": dir.path("b.odg") }));
    run(&mut back, "file.save_as", json!({ "path": dir.path("c.drawio") }));
    let meta = part_of(&dir.read("b.odg"), "meta.xml");
    let drawio = String::from_utf8(dir.read("c.drawio")).unwrap();
    for name in ["BuildNumberEdited", "IsMetric"] {
        assert!(!meta.contains(name), "{name} in meta.xml: {meta}");
        assert!(!drawio.contains(name), "{name} in the .drawio: {drawio}");
    }
}
