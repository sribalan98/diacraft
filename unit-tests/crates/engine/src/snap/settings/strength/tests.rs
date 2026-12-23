use std::sync::Arc;

use diacraft_doc::Document;

use super::super::SnapSettings;
use super::super::tests::{doc_with, words};
use super::*;

#[test]
fn the_switches_are_the_parts_and_nothing_else_is() {
    let mut doc = doc_with(&SnapSettings::default().words());
    let before = doc.snap_words();
    assert!(SnapSettings { snap: false, ..SnapSettings::default() }.apply(&mut doc));
    assert_eq!(doc.snap_words(), before, "a switch moves no word, and the flag 32768 is not set");
    let child = doc.diacraft_child("snap").unwrap();
    assert_eq!((child.attrs.get("snap"), child.attrs.get("glue"), child.attrs.len()), (Some("0"), Some("1"), 2));
    assert!(!SnapSettings::of(&doc).snap && SnapSettings::of(&doc).glue);
    // Back on, and the child goes (a file with no choice has no part).
    assert!(SnapSettings::default().apply(&mut doc));
    assert!(doc.diacraft_child("snap").is_none() && doc.diacraft.is_none());
    // A held flag 32768 is not the switch.
    let doc = doc_with(&words(Some("32777"), Some("98615"), None, None));
    let s = SnapSettings::of(&doc);
    assert!(s.snap && s.glue);
}

#[test]
fn the_strengths_are_kept_in_the_part_for_the_values_that_are_not_the_defaults_only() {
    let mut doc = doc_with(&SnapSettings::default().words());
    let before = doc.snap_words();
    assert!(SnapSettings { strength: Strength { grid: 9, extensions: 0, ..Strength::default() }, ..SnapSettings::default() }.apply(&mut doc));
    assert_eq!(doc.snap_words(), before, "no word holds a strength");
    let child = doc.diacraft_child("snap").unwrap();
    let held: Vec<(&str, &str)> = child.attrs.iter().collect();
    assert_eq!(held, [("strength_grid", "9"), ("strength_extensions", "0")], "in the order of the tab, the defaults left out");
    let read = SnapSettings::of(&doc);
    assert_eq!((read.strength.grid, read.strength.extensions, read.strength.ruler), (9, 0, 4));
    // A switch beside them: the switches first, and the strengths stay.
    assert!(SnapSettings { snap: false, ..read }.apply(&mut doc));
    let held: Vec<(&str, &str)> = doc.diacraft_child("snap").unwrap().attrs.iter().collect();
    assert_eq!(held, [("snap", "0"), ("glue", "1"), ("strength_grid", "9"), ("strength_extensions", "0")]);
    // A strength beside a switch: the switch stays.
    let read = SnapSettings::of(&doc);
    assert!(SnapSettings { strength: Strength { guides: 11, ..read.strength }, ..read }.apply(&mut doc));
    let now = SnapSettings::of(&doc);
    assert!(!now.snap && now.glue && now.strength.guides == 11 && now.strength.grid == 9);
    // The defaults again take the attributes out, and the child, and the part.
    assert!(SnapSettings::default().apply(&mut doc));
    assert!(doc.diacraft_child("snap").is_none() && doc.diacraft.is_none(), "a drawing with the defaults has no part");
}

#[test]
fn an_attribute_that_is_not_a_strength_in_range_is_not_read_and_is_dropped_by_the_next_change() {
    let mut doc = Document::new_blank();
    let odd =
        [("strength_grid", "1000"), ("strength_ruler", "-1"), ("strength_guides", "ten"), ("strength_points", " 7"), ("strength_extensions", "21")];
    assert!(doc.set_diacraft_child("snap", Some(&odd)));
    let read = SnapSettings::of(&doc);
    assert_eq!(read.strength, Strength { extensions: 21, ..Strength::default() });
    assert!(SnapSettings { strength: Strength { points: 3, ..read.strength }, ..read }.apply(&mut doc));
    let held: Vec<(&str, &str)> = doc.diacraft_child("snap").unwrap().attrs.iter().collect();
    assert_eq!(held, [("strength_points", "3"), ("strength_extensions", "21")], "what was not read is not kept");
}

#[test]
fn data_of_another_version_holds_no_strength_and_refuses_one() {
    let mut doc = Document::new_blank();
    doc.diacraft = Some(Arc::new(diacraft_doc::RawElement {
        name: Arc::from("dc:Data"),
        attrs: diacraft_doc::RawAttrs::from_pairs([("xmlns:dc", diacraft_doc::DIACRAFT_URN), ("dc:version", "7")]),
        children: vec![diacraft_doc::RawNode::Element(diacraft_doc::RawElement {
            name: Arc::from("dc:snap"),
            attrs: diacraft_doc::RawAttrs::from_pairs([("strength_grid", "40")]),
            children: Vec::new(),
        })],
    }));
    let kept = doc.diacraft.clone();
    assert_eq!(SnapSettings::of(&doc).strength, Strength::default());
    assert!(!SnapSettings { strength: Strength { grid: 8, ..Strength::default() }, ..SnapSettings::default() }.apply(&mut doc), "refused");
    assert_eq!(doc.diacraft, kept);
}
