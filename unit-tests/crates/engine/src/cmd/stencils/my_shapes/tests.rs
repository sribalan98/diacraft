use std::path::Path;

use diacraft_doc::Document;
use diacraft_prefs::MyShapesName;

use super::add_all;
use super::copy::{MAX_STENCIL_MASTERS, Picked, add_copy, add_copy_within};
use super::place::{exact, making, name_of, path_of};
use crate::stencil::{self, Copying, Units};

fn name(text: &str) -> MyShapesName {
    MyShapesName::parse(text).unwrap()
}

/// A document that holds the master `key` of Basic Shapes, and where.
fn source_of(key: &str) -> Picked {
    let basic = stencil::named_stencil("basic").unwrap();
    let mut doc = stencil::editable::blank("test", Units::Us).unwrap();
    let master = stencil::find_master_in(basic, key).unwrap();
    let id = stencil::ensure_master_in(&mut doc, master, Units::Us).unwrap();
    let position = doc.masters.iter().position(|m| m.id == id).unwrap();
    Picked { doc, position }
}

fn names_of(doc: &Document) -> Vec<String> {
    doc.masters.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect()
}

#[test]
fn the_place_of_a_file_names_it_back_and_a_path_of_the_disk_names_none() {
    let place = path_of(&name("Pipes.vssx"));
    assert_eq!(name_of(&place), Some(name("Pipes.vssx")));
    for other in ["/tmp/Pipes.vssx", "Pipes.vssx", "my-shapes:/a/b.vssx", "my-shapes:/../x.vssx", "my-shapes:/x.txt", "my-shapes:", "my-shapes:/"] {
        assert_eq!(name_of(Path::new(other)), None, "{other}");
    }
}

#[test]
fn a_name_is_taken_as_given_to_open_and_with_a_type_added_to_make() {
    assert_eq!(exact("Pipes.vssx", "x").unwrap(), name("Pipes.vssx"));
    assert!(exact("Pipes", "x").is_err());
    assert_eq!(making("Pipes", "x").unwrap(), name("Pipes.diacraft-stencil"));
    assert_eq!(making("Pipes.vssm", "x").unwrap(), name("Pipes.vssm"));
    assert!(making("a/b", "x").is_err());
}

#[test]
fn a_copy_is_always_added_and_a_name_the_target_holds_gains_a_number() {
    let picked = source_of("rectangle");
    let mut target = stencil::editable::blank("test", Units::Us).unwrap();
    let first = add_copy(&mut Copying::of_picked(), &mut target, &picked, "Mine").unwrap();
    let second = add_copy(&mut Copying::of_picked(), &mut target, &picked, "Mine").unwrap();
    let third = add_copy(&mut Copying::of_picked(), &mut target, &picked, "Mine").unwrap();
    assert_eq!(first.name, first.from);
    assert_eq!((second.name.as_str(), third.name.as_str()), (format!("{}.1", first.from).as_str(), format!("{}.2", first.from).as_str()));
    assert_eq!(names_of(&target), [first.name.clone(), second.name.clone(), third.name.clone()]);
    let ids: Vec<u32> = target.masters.iter().map(|m| m.id).collect();
    assert_eq!(ids, [first.id, second.id, third.id]);
    assert!(ids[0] != ids[1] && ids[1] != ids[2], "three masters of their own: {ids:?}");
    // The copies are the one master drawn three times: the same shapes, but never the same master.
    let shapes: Vec<usize> = target.masters.iter().map(|m| m.shapes.len()).collect();
    assert!(shapes.iter().all(|n| *n == shapes[0] && *n > 0), "{shapes:?}");
}

#[test]
fn a_copy_keeps_the_name_of_the_master_it_came_from_in_its_answer_and_is_refused_past_the_most() {
    let picked = source_of("rectangle");
    let mut target = stencil::editable::blank("test", Units::Us).unwrap();
    add_copy_within(&mut Copying::of_picked(), &mut target, &picked, "Mine", 1).unwrap();
    let words = add_copy_within(&mut Copying::of_picked(), &mut target, &picked, "Mine", 1).unwrap_err();
    assert_eq!(words, "Mine holds 1 masters, the most a stencil may hold here.");
    assert_eq!(target.masters.len(), 1, "nothing was added");
    assert_eq!(MAX_STENCIL_MASTERS, 4_096);
}

#[test]
fn a_position_that_is_no_master_is_refused_in_words() {
    let picked = Picked { position: 99, ..source_of("rectangle") };
    let mut target = stencil::editable::blank("test", Units::Us).unwrap();
    assert_eq!(add_copy(&mut Copying::of_picked(), &mut target, &picked, "Mine").unwrap_err(), "the stencil has no such master");
    assert!(target.masters.is_empty());
}

/// A copy is named as the master was: its `Name`, and its `NameU` where the `Name` is blank, as a listing names it. Catches a blank `Name` that is taken before its
/// `NameU` and gives the copy the name `Master`.
#[test]
fn a_copy_of_a_master_with_a_blank_name_takes_its_universal_name() {
    let master =
        diacraft_doc::Master { name: Some(std::sync::Arc::from(" ")), name_u: Some(std::sync::Arc::from("Bolt")), ..diacraft_doc::Master::default() };
    assert_eq!(super::copy::name_of_master(&master), "Bolt");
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

/// The masters a person picks are copied in one command: a style they share is read once. Catches a copy that works out the whole chain of styles again for each of them.
#[test]
fn the_masters_picked_together_read_a_chain_of_styles_they_share_once() {
    const STYLES: u32 = 60;
    const MASTERS: u32 = 40;
    let source = chained(STYLES, MASTERS);
    let picked: Vec<Picked> = (0..source.masters.len()).map(|position| Picked { doc: source.clone(), position }).collect();
    let mut target = stencil::editable::blank("test", Units::Us).unwrap();
    crate::tally::stencil::reset();
    assert_eq!(add_all(&mut target, &picked, "Mine").unwrap().len(), picked.len());
    let prints = crate::tally::stencil::sheets_fingerprinted();
    let linear = 4 * usize::try_from(STYLES + MASTERS).unwrap();
    assert!(prints <= linear, "{MASTERS} masters on one chain of {STYLES} styles cost {prints} fingerprints of styles, more than {linear}");
}
