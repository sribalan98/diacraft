//! A refresh leaves out the rows the person left out at import, and a row they kept stays in when a row they left out has its key,
//! through `Session::execute` as the control channel, the CLI and MCP call it. The files are real ones in a scratch folder. All values are invented.

use base64::Engine as _;
use diacraft_engine::Session;
use serde_json::{Value, json};

use super::{number_of, rows};
use crate::draw::data::shapedata::{refused, value_of};
use crate::draw::shapes::edit::drop_shape;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// `text` imported as `people.csv` with the rows `filter` kept and the key the import suggests; the id of the data set.
fn import_keeping(s: &mut Session, dir: &Dir, text: &str, filter: Value) -> u32 {
    let path = dir.write("people.csv", text.as_bytes());
    number_of(&run(s, "data.import", json!({"kind": "csv", "path": path, "filter": filter}))["set"])
}

/// The rows by their ids, each with its two values.
fn pairs(s: &mut Session, set: u32) -> Vec<(u32, String, String)> {
    rows(s, set).into_iter().map(|(id, values)| (id, values[0].clone(), values[1].clone())).collect()
}

fn pair(id: u32, key: &str, name: &str) -> (u32, String, String) {
    (id, key.to_owned(), name.to_owned())
}

fn key_columns(s: &mut Session) -> Value {
    run(s, "data.sets", json!({}))["sets"][0]["key"].clone()
}

/// A rectangle linked to row `row` of the set.
fn linked(s: &mut Session, set: u32, row: u32, x: f64) -> u32 {
    let shape = drop_shape(s, "rectangle", x, 4.0);
    run(s, "data.link", json!({"set": set, "row": row, "shapes": [shape]}));
    shape
}

fn name_of(s: &Session, shape: u32) -> String {
    value_of(s, shape, "_VisDM_Name", "Value").unwrap()
}

#[test]
fn a_kept_row_stays_in_when_a_row_left_out_after_it_has_its_key() {
    let dir = Dir::new();
    let mut s = blank_session();
    // The key is ID: its values are all different among the rows kept, 1 and 2.
    let set = import_keeping(&mut s, &dir, "ID,Name\n1,Ann\n2,Bo\n2,Cy\n", json!([1, 2]));
    assert_eq!(key_columns(&mut s), json!({"by": "columns", "columns": ["ID"]}));
    let bo = linked(&mut s, set, 2, 4.0);
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(pairs(&mut s, set), [pair(1, "1", "Ann"), pair(2, "2", "Bo")]);
    assert_eq!(name_of(&s, bo), "Bo");
    // Again: the same rows.
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(pairs(&mut s, set), [pair(1, "1", "Ann"), pair(2, "2", "Bo")]);
}

#[test]
fn a_kept_row_stays_in_when_a_row_left_out_before_it_has_its_key() {
    let dir = Dir::new();
    let mut s = blank_session();
    // Cy is left out, and comes first in the file: the row that stays is the one the set holds, Bo.
    let set = import_keeping(&mut s, &dir, "ID,Name\n1,Ann\n2,Cy\n2,Bo\n", json!([1, 3]));
    let bo = linked(&mut s, set, 2, 4.0);
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(pairs(&mut s, set), [pair(1, "1", "Ann"), pair(2, "2", "Bo")]);
    assert_eq!(name_of(&s, bo), "Bo");
}

#[test]
fn a_kept_row_whose_values_changed_in_the_file_keeps_its_place_among_its_key() {
    let dir = Dir::new();
    let mut s = blank_session();
    let set = import_keeping(&mut s, &dir, "ID,Name\n1,Ann\n2,Bo\n2,Cy\n", json!([1, 2]));
    let bo = linked(&mut s, set, 2, 4.0);
    dir.write("people.csv", b"ID,Name\n1,Ann\n2,Bob\n2,Cy\n");
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(pairs(&mut s, set), [pair(1, "1", "Ann"), pair(2, "2", "Bob")]);
    assert_eq!(name_of(&s, bo), "Bob");
}

#[test]
fn a_row_added_with_the_key_of_a_row_left_out_stays_out() {
    let dir = Dir::new();
    let mut s = blank_session();
    let set = import_keeping(&mut s, &dir, "ID,Name\n1,Ann\n2,Bo\n3,Cy\n", json!([1, 2]));
    dir.write("people.csv", b"ID,Name\n1,Ann\n2,Bo\n3,Cy\n3,Di\n4,Ed\n");
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(pairs(&mut s, set), [pair(1, "1", "Ann"), pair(2, "2", "Bo"), pair(3, "4", "Ed")]);
}

#[test]
fn another_key_tells_a_kept_row_from_a_row_left_out_that_has_its_key() {
    let dir = Dir::new();
    let mut s = blank_session();
    let set = import_keeping(&mut s, &dir, "ID,Name\n1,Ann\n2,Cy\n2,Bo\n", json!([1, 3]));
    // Name tells every row apart: Cy stays out, Bo stays in.
    run(&mut s, "data.configure_refresh", json!({"set": set, "key": ["Name"]}));
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(pairs(&mut s, set), [pair(1, "1", "Ann"), pair(2, "2", "Bo")]);
}

#[test]
fn a_set_with_no_path_to_read_asks_for_the_file_again_when_its_key_changes() {
    let mut s = blank_session();
    // The file's bytes came with the call, as the browser's do: the set holds the file's name and no path.
    let bytes = base64::engine::general_purpose::STANDARD.encode("ID,Name\n1,Ann\n2,Bo\n3,Cy\n");
    let set = number_of(&run(&mut s, "data.import", json!({"kind": "csv", "path": "people.csv", "bytes": bytes, "filter": [1, 2]}))["set"]);
    let why = refused(&mut s, "data.configure_refresh", json!({"set": set, "key": ["Name"]}));
    assert!(why.contains("Change Data Source"), "{why}");
    assert!(!why.contains("refresh the data set first"), "{why}");
}
