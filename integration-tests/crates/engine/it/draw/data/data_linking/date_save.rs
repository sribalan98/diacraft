//! A `.vsdx` save writes the `DATETIME` formula beside a linked or a typed Shape Data date, and a refresh or an entry writes over a date that has one (vectors).

use diacraft_engine::Session;
use serde_json::json;

use super::{link_row, rect};
use crate::draw::data::shapedata::{cell, set as type_value};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const DUE: &str = "_VisDM_Due";

/// The drawing of `s` saved as `name` and opened in a session of its own.
fn reopened(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let drawing = dir.path(name);
    run(s, "file.save_as", json!({"path": drawing}));
    let mut other = blank_session();
    run(&mut other, "file.open", json!({"path": drawing}));
    other
}

/// The formula, the value and the unit of the `Value` cell of the field `Due` of shape `id`.
fn due(s: &Session, id: u32) -> (Option<String>, Option<String>, Option<String>) {
    cell(s, id, DUE, "Value").expect("the field is on the shape")
}

/// What `due` gives for a date constant (no formula) or a date that has `formula`.
fn date(formula: Option<&str>, value: &str) -> (Option<String>, Option<String>, Option<String>) {
    (formula.map(str::to_owned), Some(value.to_owned()), Some("DATE".to_owned()))
}

#[test]
fn drs_v11_a_vsdx_save_writes_the_formula_of_a_linked_and_of_a_typed_date_and_a_refresh_writes_over_it() {
    let dir = Dir::new();
    let mut s = blank_session();
    let csv = dir.write("due.csv", b"ID,Due\n1,2026-03-04\n2,2026-03-05\n");
    let set = u32::try_from(run(&mut s, "data.import", json!({"kind": "csv", "path": csv, "key": ["ID"]}))["set"].as_u64().unwrap()).unwrap();
    let (a, b) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    link_row(&mut s, set, 1, &[a]);
    link_row(&mut s, set, 2, &[b]);
    type_value(&mut s, b, DUE, "3/4/2026 12:00 pm");
    assert_eq!(due(&s, a), date(None, "2026-03-04T00:00:00"), "the session holds a constant");

    let mut other = reopened(&mut s, &dir, "due.vsdx");
    assert_eq!(due(&other, a), date(Some("DATETIME(46085)"), "2026-03-04T00:00:00"), "a linked date");
    assert_eq!(due(&other, b), date(Some("DATETIME(46085.5)"), "2026-03-04T12:00:00"), "a typed date, with its time");

    // A refresh writes the value of the file over the formula, and the next save writes the formula of that.
    dir.write("due.csv", b"ID,Due\n1,2026-03-06\n2,2026-03-05\n");
    run(&mut other, "data.refresh", json!({"trust": true}));
    assert_eq!(due(&other, a), date(None, "2026-03-06T00:00:00"), "a constant again");
    let mut again = reopened(&mut other, &dir, "due2.vsdx");
    assert_eq!(due(&again, a), date(Some("DATETIME(46087)"), "2026-03-06T00:00:00"));

    // An entry writes over it too.
    type_value(&mut again, a, DUE, "3/9/2026");
    assert_eq!(due(&again, a), date(None, "2026-03-09T00:00:00"), "a constant again");
}
