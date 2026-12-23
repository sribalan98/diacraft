use std::sync::Arc;

use super::*;
use crate::limits::Limits;

/// A sheet of the sections `keys`, in that order.
fn sheet(keys: &[(&str, Option<u32>)]) -> Sheet {
    Sheet { sections: keys.iter().map(|&(name, ix)| Arc::new(Section::new(name, ix))).collect(), ..Sheet::default() }
}

fn keys(sheet: &Sheet) -> Vec<(String, Option<u32>)> {
    sheet.sections.iter().map(|s| (s.name.as_str().to_owned(), s.ix)).collect()
}

/// What `put` makes of the sections `held` under `order`.
fn ordered(held: &[(&str, Option<u32>)], order: Option<&str>) -> Vec<(String, Option<u32>)> {
    let limits = Limits::default();
    let mut sheet = sheet(held);
    put(&mut Reader::new(&limits), &mut sheet, order).unwrap_or_else(|e| panic!("{e}"));
    keys(&sheet)
}

/// A style whose sections stand as the reader puts them (the markup's first, then the entry's) says no order: with none of the markup's, with one the model lacks among them, with an empty sheet.
#[test]
fn a_style_in_the_readers_order_says_none() {
    let native = sheet(&[("Character", None), ("Paragraph", None), ("Tabs", None)]);
    for model in [
        &[][..],
        &[("LineGradient", None)][..],
        &[("Character", None), ("Paragraph", None), ("Tabs", None)][..],
        &[("Character", None), ("Tabs", None), ("LineGradient", None), ("Geometry", Some(3))][..],
        &[("Tabs", None), ("FillGradient", None), ("LineGradient", None)][..],
    ] {
        assert_eq!(said(&sheet(model), &native), None, "{model:?}");
        assert_eq!(said(&sheet(model), &Sheet::default()), None, "{model:?} with no markup");
    }
}

/// A style in any other order says it, and the sections the reader has put together stand as the model's when it is read.
#[test]
fn a_style_in_another_order_says_it_and_is_read_in_it() {
    let native = [("Character", None), ("Paragraph", None)];
    for model in [
        &[("LineGradient", None), ("Paragraph", None)][..],
        &[("Paragraph", None), ("Character", None)][..],
        &[("Character", None), ("Geometry", Some(4)), ("Geometry", Some(2)), ("Paragraph", None)][..],
        &[("Character", None), ("Character", Some(0)), ("Paragraph", None)][..],
        &[("A name.of 2 words", None), ("Paragraph", None)][..],
    ] {
        let wanted = sheet(model);
        let order = said(&wanted, &sheet(&native)).unwrap_or_else(|| panic!("no order of {model:?}"));
        // As the reader puts them together: the markup's the model has, then the others.
        let mut read: Vec<(&str, Option<u32>)> = native.iter().filter(|k| model.contains(k)).copied().collect();
        read.extend(model.iter().filter(|k| !native.contains(k)));
        assert_ne!(read, model, "the reader's own order is another");
        assert_eq!(ordered(&read, Some(&order)), keys(&wanted), "{order}");
    }
}

/// Two sections of one key are told apart by no token: no order is said, and the check of the save judges what is read.
#[test]
fn a_style_with_two_sections_of_one_key_says_none() {
    assert_eq!(said(&sheet(&[("User", None), ("User", None), ("Paragraph", None)]), &sheet(&[("Paragraph", None)])), None);
}

/// An order of another program's making: a section it does not name stands last, one it names twice stands by the first, and what names no section of the sheet is nothing.
#[test]
fn an_order_is_read_for_what_it_names() {
    let held = [("Character", None), ("Paragraph", None), ("LineGradient", None)];
    let named = |names: &[&str]| names.iter().map(|n| ((*n).to_owned(), None)).collect::<Vec<_>>();
    assert_eq!(ordered(&held, None), named(&["Character", "Paragraph", "LineGradient"]), "no order said");
    assert_eq!(ordered(&held, Some("")), named(&["Character", "Paragraph", "LineGradient"]), "an empty one");
    assert_eq!(ordered(&held, Some("s.LineGradient._")), named(&["LineGradient", "Character", "Paragraph"]));
    assert_eq!(ordered(&held, Some("s.LineGradient._ s.Paragraph._ s.LineGradient._")), named(&["LineGradient", "Paragraph", "Character"]));
    assert_eq!(
        ordered(&held, Some("s.None._ c.Paragraph s.Paragraph.x name \u{e9} s.Paragraph._")),
        named(&["Paragraph", "Character", "LineGradient"])
    );
}

/// The tokens and the sections are items of the read, and a list longer than a sheet holds sections is read that far.
#[test]
fn an_order_is_charged_and_read_to_a_cap() {
    let small = Limits { max_items: 4, ..Limits::default() };
    let mut two = sheet(&[("A", None), ("B", None)]);
    assert!(put(&mut Reader::new(&small), &mut two, Some("s.B._ s.A._")).is_ok(), "two tokens and two sections");
    assert!(put(&mut Reader::new(&small), &mut two, Some("s.B._ s.A._ s.C._")).is_err(), "one token more");
    let long = format!("{}s.B._", "s.C._ ".repeat(MAX_SECTIONS_PER_SHEET));
    assert_eq!(
        ordered(&[("A", None), ("B", None)], Some(&long)),
        [("A".to_owned(), None), ("B".to_owned(), None)],
        "the token past the cap is not read"
    );
}
