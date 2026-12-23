//! Unit tests of the names and places of the commands that add masters.

use std::sync::Arc;

use diacraft_doc::{Document, Master};

use super::*;

fn with(names: &[&str]) -> Document {
    let mut doc = Document::new_blank();
    for (k, name) in names.iter().enumerate() {
        let master = Master { id: u32::try_from(k).unwrap() + 1, name: Some(Arc::from(*name)), name_u: Some(Arc::from(*name)), ..Master::default() };
        doc.add_master(master).unwrap();
    }
    doc
}

/// The name of a master with none given is the first free `Master.n` from 0, in any letter case. Catches a name that counts past a gap and one that ignores case.
#[test]
fn the_default_name_is_the_first_master_number_no_master_holds() {
    assert_eq!(free_name(&with(&[])), "Master.0");
    assert_eq!(free_name(&with(&["Master.0", "Master.1"])), "Master.2");
    assert_eq!(free_name(&with(&["Master.0", "master.2"])), "Master.1");
    assert_eq!(free_name(&with(&["mASTER.0"])), "Master.1");
}

/// A name another master holds gets a number, the first that no master holds. Catches a copy that keeps a taken name and a number that is taken too.
#[test]
fn a_name_the_list_holds_is_numbered_and_one_it_does_not_is_kept() {
    let doc = with(&["Star", "Star.1"]);
    assert_eq!(apart(&doc, "Box"), "Box");
    assert_eq!(apart(&doc, "star"), "star.2");
    assert_eq!(apart(&doc, "Star.1"), "Star.1.1");
}

/// A copy whose name another master holds is renamed, both names with the same number, and one whose name is free stays. Catches a clash that is kept and a `NameU` that is left behind.
#[test]
fn a_copy_that_clashes_in_name_is_numbered_in_both_names() {
    let mut doc = with(&["Star", "Star"]);
    keep_apart(&mut doc, 2, "master.copy_to").unwrap();
    let held: Vec<(Option<String>, Option<String>)> =
        doc.masters.iter().map(|m| (m.name.as_deref().map(str::to_owned), m.name_u.as_deref().map(str::to_owned))).collect();
    assert_eq!(held[0], (Some("Star".to_owned()), Some("Star".to_owned())));
    assert_eq!(held[1], (Some("Star.1".to_owned()), Some("Star.1".to_owned())));
    keep_apart(&mut doc, 1, "master.copy_to").unwrap();
    assert_eq!(doc.masters.iter().next().and_then(|m| m.name.as_deref()), Some("Star"), "a master nothing clashes with stays");
}

/// A place a platform cannot hold is the end. Catches a place that wraps.
#[test]
fn a_place_is_the_number_or_the_end() {
    assert_eq!(place_of(None), None);
    assert_eq!(place_of(Some(3)), Some(3));
}

/// A drawing whose masters are named `names(k)` for `k` in `0..count`, both names the same.
fn named_by(count: usize, names: impl Fn(usize) -> String) -> Document {
    let mut doc = Document::new_blank();
    for k in 0..count {
        let name: Arc<str> = Arc::from(names(k).as_str());
        let master = Master { id: u32::try_from(k).unwrap() + 1, name: Some(Arc::clone(&name)), name_u: Some(name), ..Master::default() };
        doc.add_master(master).unwrap();
    }
    doc
}

/// A file may bring as many masters as a drawing holds, each named as the next default name would be: New Master still finds the one free name at once. Catches a search that reads every
/// master again for each name it tries, which takes billions of steps (and minutes) for such a file.
#[test]
fn the_default_name_is_found_at_once_among_as_many_masters_as_a_drawing_holds() {
    let count = diacraft_doc::MAX_MASTERS - 1;
    let doc = named_by(count, |k| format!("Master.{k}"));
    assert_eq!(free_name(&doc), format!("Master.{count}"));
}

/// A pasted master whose name and every numbered form of it are held gets the one free number at once. Catches the same search per name in `apart`.
#[test]
fn a_numbered_name_is_found_at_once_among_as_many_masters_as_a_drawing_holds() {
    let count = diacraft_doc::MAX_MASTERS - 1;
    let doc = named_by(count, |k| if k == 0 { "Star".to_owned() } else { format!("Star.{k}") });
    assert_eq!(apart(&doc, "star"), format!("star.{count}"));
}

/// A copied master whose name clashes is given the one free number at once, in both names. Catches the same search per number in `keep_apart`.
#[test]
fn a_clashing_copy_is_numbered_at_once_among_as_many_masters_as_a_drawing_holds() {
    let count = diacraft_doc::MAX_MASTERS - 1;
    let mut doc = named_by(count, |k| match k {
        0 => "Star".to_owned(),
        k if k + 1 == diacraft_doc::MAX_MASTERS - 1 => "Star".to_owned(),
        k => format!("Star.{k}"),
    });
    let copy = u32::try_from(count).unwrap();
    keep_apart(&mut doc, copy, "master.copy_to").unwrap();
    let last = doc.masters.iter().find(|m| m.id == copy).unwrap();
    let wanted = format!("Star.{}", count - 1);
    assert_eq!((last.name.as_deref(), last.name_u.as_deref()), (Some(wanted.as_str()), Some(wanted.as_str())));
}

/// A drawing of `masters` masters whose shapes all follow the last of a chain of `styles` styles, each style based on the one before it.
fn chained(styles: u32, masters: u32) -> Document {
    let mut doc = crate::snap::blank_drawing();
    let first = doc.styles.iter().map(|style| style.id).max().unwrap_or(0) + 1;
    for k in 0..styles {
        let based_on = Some(if k == 0 { 0 } else { first + k - 1 });
        let links = diacraft_doc::Links { line: based_on, fill: based_on, text: based_on };
        let sheet = std::sync::Arc::new(diacraft_doc::Sheet { links, ..diacraft_doc::Sheet::default() });
        let name: std::sync::Arc<str> = format!("Style {k}").into();
        doc.add_style(diacraft_doc::Style { id: first + k, name: Some(name), sheet, ..diacraft_doc::Style::default() }).unwrap();
    }
    let last = Some(first + styles - 1);
    for id in 1..=masters {
        let mut shape = diacraft_doc::Shape::new(5);
        std::sync::Arc::make_mut(&mut shape.sheet).links = diacraft_doc::Links { line: last, fill: last, text: last };
        let shapes = diacraft_doc::ShapeList::from_vec(vec![std::sync::Arc::new(shape)]);
        let name: std::sync::Arc<str> = format!("Master {id}").into();
        doc.add_master(diacraft_doc::Master { id, name: Some(name), shapes, ..Default::default() }).unwrap();
    }
    doc
}

/// The masters `master.copy_to` copies in one call share what was read of their styles. Catches a call that works out the whole chain of styles again for each master.
#[test]
fn masters_copied_in_one_call_read_a_chain_of_styles_they_share_once() {
    use serde_json::json;
    const STYLES: u32 = 60;
    const MASTERS: u32 = 40;
    let mut s = crate::Session::with_test_document(chained(STYLES, MASTERS)).unwrap();
    let stencil = s.execute("stencil.new", &json!({"units": "us"})).unwrap()["id"].clone();
    crate::tally::stencil::reset();
    let keys: Vec<u32> = (1..=MASTERS).collect();
    let answer = s.execute("master.copy_to", &json!({"from": "document", "stencil": stencil, "masters": keys})).unwrap();
    assert_eq!(answer["added"].as_array().map(Vec::len), Some(usize::try_from(MASTERS).unwrap()), "{answer}");
    let prints = crate::tally::stencil::sheets_fingerprinted();
    let linear = 4 * usize::try_from(STYLES + MASTERS).unwrap();
    assert!(prints <= linear, "{MASTERS} masters on one chain of {STYLES} styles cost {prints} fingerprints of styles, more than {linear}");
}
