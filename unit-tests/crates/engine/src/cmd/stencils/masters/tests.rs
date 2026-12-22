use std::sync::Arc;

use diacraft_doc::{Document, Master, RawAttrs};

use super::*;
use crate::stencil::document_stencil::Use;

fn master(name: &str, name_u: &str) -> Master {
    Master { id: 1, name: Some(Arc::from(name)), name_u: Some(Arc::from(name_u)), ..Master::default() }
}

#[test]
fn a_name_of_one_to_255_characters_with_no_control_character_passes() {
    for good in ["a", "Box", "Process step 2", "Ünïcode ✓", &"x".repeat(255), &"é".repeat(255)] {
        assert_eq!(check_name(good), Ok(()), "{good:?}");
    }
}

#[test]
fn a_name_that_breaks_the_rule_is_refused_with_the_rules_words() {
    let long = "x".repeat(256);
    let long_wide = "é".repeat(256);
    let huge = "x".repeat(1_000_000);
    for bad in ["", " ", "  \u{a0} ", "a\tb", "a\nb", "a\u{0}b", "a\u{7f}b", "a\u{85}b", long.as_str(), long_wide.as_str(), huge.as_str()] {
        assert_eq!(check_name(bad), Err("A master's name is 1 to 255 characters, with no control character."), "{bad:?}");
    }
}

#[test]
fn every_control_character_below_a_space_is_refused() {
    for byte in 0_u8..0x20 {
        let name = format!("a{}b", char::from(byte));
        assert!(check_name(&name).is_err(), "{byte:#x}");
    }
}

#[test]
fn no_stencil_given_or_the_document_names_the_drawing() {
    let s = Session::isolated();
    assert_eq!(resolve(&s, None, "master.rename").unwrap(), Target::Drawing);
    assert_eq!(resolve(&s, Some("document"), "master.rename").unwrap(), Target::Drawing);
}

#[test]
fn a_built_in_stencil_is_refused_in_the_words_of_the_rule() {
    let s = Session::isolated();
    let message = resolve(&s, Some("basic"), "master.rename").unwrap_err().to_string();
    assert!(
        message.contains(&format!("{} comes with DiaCraft and cannot be changed: Save As makes a copy you can edit", crate::stencil::STENCIL_NAME)),
        "{message}"
    );
}

#[test]
fn a_bundled_stencil_is_refused_whether_or_not_it_is_open() {
    let s = Session::isolated();
    let Some(row) = crate::stencil::bundled_rows::rows().first() else { return };
    let message = resolve(&s, Some(row.id), "master.delete").unwrap_err().to_string();
    assert!(message.contains(row.title) && message.contains("comes with DiaCraft and cannot be changed"), "{message}");
}

#[test]
fn a_stencil_that_is_not_open_is_refused_by_its_id() {
    let s = Session::isolated();
    let message = resolve(&s, Some("file-9"), "master.delete").unwrap_err().to_string();
    assert!(message.contains("file-9") && message.contains("stencil.list"), "{message}");
}

#[test]
fn a_rename_writes_both_names_when_they_were_equal_and_marks_them_custom() {
    let mut m = master("Box", "Box");
    assert!(write_name(&mut m, "Crate", &Universal::Follow));
    assert_eq!((m.name.as_deref(), m.name_u.as_deref()), (Some("Crate"), Some("Crate")));
    assert_eq!((m.raw.get("IsCustomName"), m.raw.get("IsCustomNameU")), (Some("1"), Some("1")));
}

#[test]
fn a_rename_keeps_a_universal_name_that_differed() {
    let mut m = master("Box", "Box_u");
    assert!(write_name(&mut m, "Crate", &Universal::Follow));
    assert_eq!((m.name.as_deref(), m.name_u.as_deref()), (Some("Crate"), Some("Box_u")));
    assert_eq!((m.raw.get("IsCustomName"), m.raw.get("IsCustomNameU")), (Some("1"), None));
}

#[test]
fn a_rename_to_the_same_name_changes_nothing_once_it_is_marked() {
    let mut m = master("Crate", "Crate");
    m.raw = RawAttrs::from_pairs([("IsCustomName", "1"), ("IsCustomNameU", "1")]);
    assert!(!write_name(&mut m, "Crate", &Universal::Follow));
}

#[test]
fn a_rename_keeps_the_universal_name_a_use_finds_the_master_by() {
    let mut m = master("Dash", "Dash");
    assert!(write_name(&mut m, "Dotted", &Universal::Keep));
    assert_eq!((m.name.as_deref(), m.name_u.as_deref()), (Some("Dotted"), Some("Dash")));
    assert_eq!((m.raw.get("IsCustomName"), m.raw.get("IsCustomNameU")), (Some("1"), None));
}

#[test]
fn a_rename_gives_a_master_with_no_universal_name_its_old_name_when_a_use_finds_it_by_that() {
    let mut m = Master { name: Some(Arc::from("Dash")), name_u: None, ..Master::default() };
    assert!(write_name(&mut m, "Dotted", &Universal::Give(Arc::from("Dash"))));
    assert_eq!((m.name.as_deref(), m.name_u.as_deref()), (Some("Dotted"), Some("Dash")));
    assert_eq!((m.raw.get("IsCustomName"), m.raw.get("IsCustomNameU")), (Some("1"), Some("1")));
}

#[test]
fn an_attribute_is_set_in_place_and_added_after_the_others() {
    let mut raw = RawAttrs::from_pairs([("A", "1"), ("IsCustomName", "0"), ("B", "2")]);
    set_raw(&mut raw, "IsCustomName", "1");
    let pairs: Vec<(&str, &str)> = raw.iter().collect();
    assert_eq!(pairs, [("A", "1"), ("IsCustomName", "1"), ("B", "2")]);
    set_raw(&mut raw, "New", "x");
    assert_eq!(raw.iter().last(), Some(("New", "x")));
}

#[test]
fn the_users_of_a_master_are_counted_in_words() {
    let only = |shapes, styles, pages, masters, graphics| Use {
        shapes,
        styles,
        pages,
        masters,
        document: 0,
        graphics,
        by_universal_name: false,
        by_name: false,
    };
    assert_eq!(users(only(1, 0, 0, 0, 0)), "1 shape");
    assert_eq!(users(only(12, 0, 0, 0, 0)), "12 shapes");
    assert_eq!(users(only(0, 1, 0, 0, 0)), "1 style");
    assert_eq!(users(only(2, 3, 0, 0, 0)), "2 shapes and 3 styles");
    assert_eq!(users(only(0, 0, 1, 0, 0)), "1 page");
    assert_eq!(users(only(0, 0, 0, 2, 0)), "2 masters");
    assert_eq!(users(only(0, 0, 0, 0, 1)), "1 data graphic");
    assert_eq!(users(only(2, 1, 1, 0, 3)), "2 shapes, 1 style, 1 page and 3 data graphics");
}

#[test]
fn a_master_with_no_name_is_called_by_its_id() {
    let m = Master { id: 7, ..Master::default() };
    assert_eq!(named(&m), "Master 7");
}

#[test]
fn a_copy_name_stays_apart_from_every_name_in_any_case() {
    let mut doc = Document::new_blank();
    for (id, name, name_u) in [(1, Some("Box"), None), (2, Some("box.1"), None), (3, None, Some("bOX.3"))] {
        doc.add_master(Master { id, name: name.map(Arc::from), name_u: name_u.map(Arc::from), ..Master::default() }).unwrap();
    }
    assert_eq!(apart(&doc, "Box"), "Box.2");
    assert_eq!(apart(&doc, "bOX.1"), "bOX.1.1");
    assert_eq!(apart(&doc, "bOX.3"), "bOX.3.1");
    assert_eq!(apart(&doc, "Crate"), "Crate");
}

#[test]
fn a_copy_name_passes_the_numbers_both_name_fields_of_two_masters_hold() {
    let mut doc = Document::new_blank();
    for (id, name, name_u) in [(1, "Box", "Box.1"), (2, "Box.2", "Box.3")] {
        doc.add_master(Master { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name_u)), ..Master::default() }).unwrap();
    }
    assert_eq!(apart(&doc, "Box"), "Box.4");
}
