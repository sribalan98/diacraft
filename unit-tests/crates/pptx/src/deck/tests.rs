use std::collections::{BTreeMap, BTreeSet};

use super::super::tests::{all, four_slides, read, slide, tree};
use super::*;

#[test]
fn each_slide_has_its_image_part_title_and_layout_relationship() {
    let mut deck = Deck::new(2, &Properties::default()).unwrap();
    deck.add(&slide("First <view>", b"one")).unwrap();
    deck.add(&slide("Second & view", b"two")).unwrap();
    let package = read(&deck.finish().unwrap());
    let presentation = package.rels("/ppt/presentation.xml").unwrap();
    assert_eq!(presentation.len(), 5);
    assert!(presentation.items.iter().any(|row| row.target.as_deref() == Some("/ppt/presProps.xml")));
    for (number, escaped_name) in [(1, "First &lt;view&gt;"), (2, "Second &amp; view")] {
        let slide = format!("/ppt/slides/slide{number}.xml");
        let image = format!("/ppt/media/image{number}.png");
        let xml = std::str::from_utf8(package.part(&slide).unwrap()).unwrap();
        assert!(xml.contains(escaped_name));
        assert!(xml.contains("<p:pic>"));
        assert_eq!(package.content_type(&image), Some("image/png"));
        assert_eq!(package.rels(&slide).unwrap().len(), 2);
    }
}

/// Every relationship leads to a part, every part but the relationships is led to and has its type, and the numbers are unique.
#[test]
fn the_package_holds_together() {
    let package = read(&four_slides());
    let parts: BTreeSet<String> = package.parts().filter(|name| !name.ends_with(".rels")).map(str::to_owned).collect();
    let mut reached = BTreeSet::new();
    let mut ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for source in std::iter::once("/").chain(parts.iter().map(String::as_str)) {
        for row in &package.rels(source).unwrap().items {
            let target = row.target.clone().expect("every relationship is internal");
            assert!(parts.contains(&target), "{source} leads to {target}, which is no part");
            reached.insert(target);
            assert!(ids.entry(source.to_owned()).or_default().insert(row.id.clone()), "{source} has {} twice", row.id);
        }
    }
    assert_eq!(reached, parts, "every part is led to");
    assert_eq!(parts.len(), 8 + 2 * 4, "the parts of the deck, its slides and their pictures, and no other");
    for part in &parts {
        let office = |kind: &str| format!("application/vnd.openxmlformats-officedocument.{kind}+xml");
        let expected = match part.as_str() {
            "/ppt/presentation.xml" => office("presentationml.presentation.main"),
            "/ppt/presProps.xml" => office("presentationml.presProps"),
            "/ppt/slideMasters/slideMaster1.xml" => office("presentationml.slideMaster"),
            "/ppt/slideLayouts/slideLayout1.xml" => office("presentationml.slideLayout"),
            "/ppt/theme/theme1.xml" => office("theme"),
            "/docProps/app.xml" => office("extended-properties"),
            "/docProps/custom.xml" => office("custom-properties"),
            "/docProps/core.xml" => "application/vnd.openxmlformats-package.core-properties+xml".to_owned(),
            slide if slide.starts_with("/ppt/slides/") => office("presentationml.slide"),
            _ => "image/png".to_owned(),
        };
        assert_eq!(package.content_type(part), Some(expected.as_str()), "{part}");
        if part.ends_with(".png") {
            continue;
        }
        let xml = package.part(part).unwrap();
        assert!(xml.starts_with(b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>"), "{part}");
        let root = tree(&package, part);
        let mut objects = BTreeSet::new();
        for el in all(&root) {
            for name in ["r:id", "r:embed"] {
                if let Some(id) = el.attr(name) {
                    assert!(ids.get(part).is_some_and(|ids| ids.contains(id)), "{part} has no relationship {id}");
                }
            }
            if el.name == "p:cNvPr" {
                assert!(objects.insert(el.attr("id").unwrap().to_owned()), "{part} has an object id twice");
            }
        }
    }
}

/// The room is what the finished file may take, and the file never takes more.
#[test]
fn a_deck_past_its_bytes_is_refused_and_one_within_them_is_no_larger() {
    let picture = vec![7_u8; 40_000];
    let most = 100_000;
    let mut deck = Deck::with_room(3, &Properties::default(), most).unwrap();
    deck.add(&slide("One", &picture)).unwrap();
    let full = deck.add(&slide("Two", &picture)).and_then(|()| deck.add(&slide("Three", &picture)));
    assert!(matches!(full, Err(Error::TooLarge)));
    let mut deck = Deck::with_room(1, &Properties::default(), most).unwrap();
    deck.add(&slide("One", &picture)).unwrap();
    assert!(deck.finish().unwrap().len() <= most);
    let long = "x".repeat(most);
    assert!(matches!(Deck::with_room(1, &Properties { title: &long, ..Properties::default() }, most), Err(Error::TooLarge)));
}
