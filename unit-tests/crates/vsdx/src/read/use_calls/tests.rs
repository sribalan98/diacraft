use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::Master;

use super::{MasterNames, use_names};

fn names(formula: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    use_names(formula, &mut found);
    found.into_iter().collect()
}

#[test]
fn a_use_names_a_master_by_a_quoted_name_or_a_guid_in_braces() {
    assert_eq!(names(r#"USE("Progress bar")"#), ["Progress bar"]);
    assert_eq!(names(r#"use ( "x" )"#), Vec::<String>::new(), "a call is the word and its bracket");
    assert_eq!(names(r#"Use( "x" )+65281"#), ["x"]);
    assert_eq!(names(r#"USE("a ""b"" c")"#), [r#"a "b" c"#]);
    assert_eq!(names("USE({abcdef01-2345-6789-abcd-ef0123456789})"), ["{abcdef01-2345-6789-abcd-ef0123456789}"]);
    assert_eq!(names(r#"IF(1,USE("a"),USE("b"))"#), ["a", "b"]);
    assert_eq!(names(r#"REUSE("a")+MY_USE("b")+USE(User.c)+USE(1)"#), Vec::<String>::new());
}

#[test]
fn a_formula_that_is_cut_short_or_hostile_is_read_once() {
    assert_eq!(names(r#"USE("no end"#), ["no end"]);
    assert_eq!(names("USE({no end"), Vec::<String>::new());
    assert_eq!(names("USE("), Vec::<String>::new());
    // A name that holds the word is one name.
    assert_eq!(names(r#"USE("USE(""x"")")"#), [r#"USE("x")"#]);
    assert_eq!(names(&"USE({".repeat(10_000)), Vec::<String>::new());
    assert_eq!(names(&format!("USE(\"{}\")", "é".repeat(100))), ["é".repeat(100)]);
}

fn master(id: u32, name_u: &str, name: &str, unique_id: Option<&str>) -> Arc<Master> {
    Arc::new(Master { id, name_u: Some(Arc::from(name_u)), name: Some(Arc::from(name)), unique_id: unique_id.map(Arc::from), ..Master::default() })
}

#[test]
fn a_name_finds_a_master_in_any_letter_case_and_a_name_as_written_wins() {
    let held = [
        master(1, "Data Graphic", "Datengrafik", Some("{ABCDEF01-2345-6789-ABCD-EF0123456789}")),
        master(2, "Arrow", "Arrow", None),
        master(3, "arrow", "Pfeil", None),
        master(4, "Éclair", "Éclair", None),
    ];
    let found = MasterNames::of(held.iter());
    let id = |used: &str| found.find(used).map(|m| m.id);
    assert_eq!(id("{abcdef01-2345-6789-abcd-ef0123456789}"), Some(1));
    assert_eq!(id("{ABCDEF01-2345-6789-ABCD-EF0123456789}"), Some(1));
    assert_eq!(id("data graphic"), Some(1));
    assert_eq!(id("DATENGRAFIK"), Some(1), "the local name, when no universal name is it");
    assert_eq!((id("Arrow"), id("arrow"), id("ARROW")), (Some(2), Some(3), Some(2)));
    assert_eq!(id("pfeil"), Some(3));
    assert_eq!(id("éclair"), Some(4));
    assert_eq!((id("{00000000-0000-0000-0000-000000000000}"), id("Nothing"), id("")), (None, None, None));
}
