use diacraft_opc::xml::{El, parse};
use diacraft_opc::{Limits, Package};

use super::*;

const LETTER: (f64, f64) = (11.0, 8.5);

pub(super) fn slide<'a>(title: &'a str, png: &'a [u8]) -> Slide<'a> {
    Slide { title, description: title, size: LETTER, hidden: false, png }
}

pub(super) fn read(bytes: &[u8]) -> Package {
    Package::read(bytes, &Limits::default()).unwrap()
}

pub(super) fn tree(package: &Package, part: &str) -> El {
    parse(package.part(part).unwrap()).unwrap()
}

/// Every element of a tree, the root first.
pub(super) fn all(root: &El) -> Vec<&El> {
    let mut found = vec![root];
    let mut at = 0;
    while let Some(el) = found.get(at).copied() {
        found.extend(el.elements());
        at += 1;
    }
    found
}

pub(super) fn four_slides() -> Vec<u8> {
    let custom = vec![CustomProperty { name: "Plot", kind: Some(CustomKind::Text), value: "12 b" }];
    let mut deck = Deck::new(4, &Properties { title: "Plan", custom, ..Properties::default() }).unwrap();
    for (title, hidden) in [("Ground", false), ("Empty", false), ("Draft", true), ("First", false)] {
        deck.add(&Slide { hidden, ..slide(title, title.as_bytes()) }).unwrap();
    }
    deck.finish().unwrap()
}

#[test]
fn the_numbers_of_the_slides_the_master_and_the_layout_are_in_their_ranges() {
    let package = read(&four_slides());
    let presentation = tree(&package, "/ppt/presentation.xml");
    let numbers = |root: &El, name: &str| -> Vec<u64> {
        all(root).into_iter().filter(|el| el.name == name).map(|el| el.attr("id").unwrap().parse().unwrap()).collect()
    };
    assert_eq!(numbers(&presentation, "p:sldId"), [256, 257, 258, 259]);
    assert_eq!(numbers(&presentation, "p:sldMasterId"), [2_147_483_648]);
    assert_eq!(numbers(&tree(&package, "/ppt/slideMasters/slideMaster1.xml"), "p:sldLayoutId"), [2_147_483_649]);
}

/// The mark is on the slides that have it and on no other, and the counts say so.
#[test]
fn a_hidden_slide_is_marked_and_counted() {
    let package = read(&four_slides());
    for (number, show) in [(1, None), (2, None), (3, Some("0")), (4, None)] {
        assert_eq!(tree(&package, &format!("/ppt/slides/slide{number}.xml")).attr("show"), show, "slide {number}");
    }
    let app = tree(&package, "/docProps/app.xml");
    assert_eq!(app.child("Slides").unwrap().text(), "4");
    assert_eq!(app.child("HiddenSlides").unwrap().text(), "1");
}

#[test]
fn a_deck_is_held_to_its_counts() {
    let none = Properties::default();
    assert!(matches!(Deck::new(0, &none), Err(Error::NoSlides)));
    assert!(matches!(Deck::new(MAX_SLIDES + 1, &none), Err(Error::TooManySlides)));
    assert!(Deck::new(MAX_SLIDES, &none).is_ok());
    let mut deck = Deck::new(1, &none).unwrap();
    assert!(matches!(deck.add(&slide("No picture", b"")), Err(Error::NoPicture)));
    assert!(matches!(deck.add(&Slide { size: (0.0, 1.0), ..slide("No size", b"one") }), Err(Error::NoPicture)));
    deck.add(&slide("One", b"one")).unwrap();
    assert!(matches!(deck.add(&slide("Two", b"two")), Err(Error::Unfinished)));
    assert!(matches!(Deck::new(2, &none).unwrap().finish(), Err(Error::Unfinished)));
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    assert_eq!(four_slides(), four_slides());
}
