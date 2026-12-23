use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Section, SectionKey, Value};

use super::*;

/// A section of the key with one cell that tells it from the others.
fn section(name: &str, ix: Option<u32>, mark: f64) -> Arc<Section> {
    let mut section = Section::new(name, ix);
    section.cells.insert(CellName::new("Mark"), Cell::constant(Value::from_number(mark).unwrap()));
    Arc::new(section)
}

/// The sections as their names, numbers and marks.
fn told(sections: &[Arc<Section>]) -> Vec<String> {
    let mark = |s: &Section| s.cells.get("Mark").and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN);
    sections.iter().map(|s| format!("{}{}={}", s.name.as_str(), s.ix.map_or(String::new(), |ix| format!("-{ix}")), mark(s))).collect()
}

#[test]
fn two_sections_of_one_name_and_number_are_told_from_two_of_two_numbers() {
    assert!(any(&[section("Character", None, 1.0), section("Character", None, 2.0)]));
    assert!(!any(&[section("Geometry", Some(0), 1.0), section("Geometry", Some(1), 2.0), section("Geometry", None, 3.0)]));
    assert!(!any(&[]));
}

#[test]
fn one_of_two_sections_that_changed_takes_both_with_it_in_the_order_of_the_sheet() {
    let all = [section("User", None, 1.0), section("Character", None, 2.0), section("User", None, 3.0)];
    assert_eq!(told(&with_twins(vec![Arc::clone(&all[2])], &all)), ["User=1", "User=3"]);
    assert_eq!(told(&with_twins(vec![Arc::clone(&all[1])], &all)), ["Character=2"]);
    // No key repeats: what changed is given back as it is, in its own order.
    let alone = [section("User", None, 1.0), section("Character", None, 2.0)];
    assert_eq!(told(&with_twins(vec![Arc::clone(&alone[1]), Arc::clone(&alone[0])], &alone)), ["Character=2", "User=1"]);
    assert!(with_twins(Vec::new(), &all).is_empty());
}

#[test]
fn the_sections_of_a_key_are_together_in_the_order_they_have() {
    let all = [section("User", None, 1.0), section("Geometry", Some(0), 2.0), section("User", None, 3.0), section("Geometry", Some(1), 4.0)];
    let keys: Vec<(SectionKey, Vec<String>)> = by_key(&all).into_iter().map(|(key, held)| (key, told(&held))).collect();
    let want = [("User", None, vec!["User=1", "User=3"]), ("Geometry", Some(0), vec!["Geometry-0=2"]), ("Geometry", Some(1), vec!["Geometry-1=4"])];
    assert_eq!(keys.len(), want.len());
    for ((key, held), (name, ix, marks)) in keys.iter().zip(want) {
        assert_eq!((key.name.as_str(), key.ix, held.iter().map(String::as_str).collect::<Vec<_>>()), (name, ix, marks));
    }
}

#[test]
fn what_is_put_over_stands_in_the_place_of_every_section_of_its_key() {
    // One in the sheet and two put: the first in its place, the second last.
    let mut sheet = vec![section("Character", None, 1.0), section("User", None, 2.0)];
    put_over(&mut sheet, vec![section("Character", None, 3.0), section("Character", None, 4.0)]);
    assert_eq!(told(&sheet), ["Character=3", "User=2", "Character=4"]);
    // Two in the sheet and one put: the other goes.
    put_over(&mut sheet, vec![section("Character", None, 5.0)]);
    assert_eq!(told(&sheet), ["Character=5", "User=2"]);
    // A key the sheet has none of is put last, in the order given; another number is another key.
    put_over(&mut sheet, vec![section("Geometry", Some(0), 6.0), section("Geometry", Some(1), 7.0), section("Geometry", Some(0), 8.0)]);
    assert_eq!(told(&sheet), ["Character=5", "User=2", "Geometry-0=6", "Geometry-1=7", "Geometry-0=8"]);
    put_over(&mut sheet, Vec::new());
    assert_eq!(sheet.len(), 5);
}
