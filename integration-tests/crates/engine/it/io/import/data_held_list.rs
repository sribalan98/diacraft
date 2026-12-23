//! A drawing whose file holds a list of data sets DiaCraft could not read, saved with a data set of its own. All values are
//! invented.

use diacraft_engine::Session;
use diacraft_opc::{Limits, Package, PackageWriter};
use serde_json::{Value, json};

use crate::draw::data::shapedata::refused;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The words.
const REFUSAL: &str = "this drawing's own data sets could not be read; saving a new one would hide them";

fn csv(dir: &Dir, name: &str) -> Value {
    json!({"kind": "csv", "path": dir.write(name, b"ID,Name\n1,Ann\n2,Bo\n")})
}

/// A `.vsdx` file whose one data set has no `ID`, so that DiaCraft holds its list as the parts it is.
fn held_list_drawing(dir: &Dir) -> Vec<u8> {
    let mut s = blank_session();
    run(&mut s, "data.import", csv(dir, "first.csv"));
    run(&mut s, "file.save_as", json!({"path": dir.path("made.vsdx")}));
    without_the_set_id(&dir.read("made.vsdx"))
}

/// `bytes` packed again, with the `ID` of the data set taken out of the list.
fn without_the_set_id(bytes: &[u8]) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let mut zip = PackageWriter::new(package.content_types_bytes()).unwrap();
    for name in package.parts() {
        let mut part = package.part(name).unwrap().to_vec();
        if name.ends_with("/recordsets.xml") {
            let text = String::from_utf8(part).unwrap().replace(r#"<DataRecordSet ID="1" "#, "<DataRecordSet ");
            part = text.into_bytes();
        }
        zip.add_with(name, &part, Some(false)).unwrap();
    }
    zip.finish().unwrap()
}

/// The names of the data sets of the drawing at `path`.
fn names(path: &str) -> Vec<String> {
    let mut s = blank_session();
    run(&mut s, "file.open", json!({"path": path}));
    s.document().unwrap().data_sets.iter().map(|set| set.name().to_owned()).collect()
}

/// The held list opened, with a data set imported beside it.
fn open_with_a_new_set(dir: &Dir) -> (Session, Vec<u8>) {
    let original = held_list_drawing(dir);
    let path = dir.write("held.vsdx", &original);
    let mut s = blank_session();
    let opened = run(&mut s, "file.open", json!({"path": path}));
    assert!(opened.to_string().contains("data"), "the open says the data is held: {opened}");
    assert!(s.document().unwrap().data_sets.iter().next().is_none());
    run(&mut s, "data.import", csv(dir, "second.csv"));
    (s, original)
}

#[test]
fn a_save_or_a_save_as_over_the_file_is_refused_and_the_file_is_kept() {
    let dir = Dir::new();
    let (mut s, original) = open_with_a_new_set(&dir);
    for (command, params) in [("file.save", json!({})), ("file.save_as", json!({"path": dir.path("held.vsdx")}))] {
        let words = refused(&mut s, command, params);
        assert!(words.contains(REFUSAL), "{command}: {words}");
        assert_eq!(dir.read("held.vsdx"), original, "{command}: nothing is written");
    }
}

#[test]
fn a_save_as_to_another_file_writes_the_drawings_sets_and_says_so_and_the_next_save_works() {
    let dir = Dir::new();
    let (mut s, original) = open_with_a_new_set(&dir);
    let saved = run(&mut s, "file.save_as", json!({"path": dir.path("other.vsdx")}));
    assert!(saved["warnings"].to_string().contains("not in the new file"), "{saved}");
    assert_eq!(dir.read("held.vsdx"), original, "the first file keeps its own list");
    assert_eq!(names(&dir.path("other.vsdx")), ["second"]);
    run(&mut s, "data.set", json!({"set": 1, "rename": "renamed"}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(names(&dir.path("other.vsdx")), ["renamed"]);
}

#[test]
fn a_save_as_to_a_diacraft_file_works_and_keeps_the_list() {
    let dir = Dir::new();
    let (mut s, _) = open_with_a_new_set(&dir);
    run(&mut s, "file.save_as", json!({"path": dir.path("native.diacraft")}));
    assert_eq!(names(&dir.path("native.diacraft")), ["second"]);
}
