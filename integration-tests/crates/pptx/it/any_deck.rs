//! Whatever names, descriptions, sizes, dates and properties the writer is given, it refuses the slide or writes a package that reads back, says what it was given, and holds together.

use std::collections::HashSet;

use diacraft_opc::xml::{El, parse};
use diacraft_opc::{Limits, Package};
use diacraft_pptx::{CustomKind, CustomProperty, Deck, Error, Properties, SLIDE_HEIGHT, SLIDE_WIDTH, Slide};
use proptest::prelude::*;

#[derive(Clone, Debug)]
struct Page {
    title: String,
    description: String,
    size: (f64, f64),
    hidden: bool,
    png: Vec<u8>,
}

type Custom = (String, Option<CustomKind>, String);

/// A text of any characters, the ones XML cannot hold and the ones it must escape more often than chance gives them.
fn text() -> impl Strategy<Value = String> {
    let character = prop_oneof![4 => any::<char>(), 3 => proptest::char::range('\0', '\u{9f}'), 2 => prop::sample::select(vec!['&', '<', '>', '"', '\'', ']', '\u{fffe}', '\u{ffff}'])];
    prop::collection::vec(character, 0..300).prop_map(String::from_iter)
}

fn date() -> impl Strategy<Value = String> {
    prop_oneof![text(), "-?[0-9]{4,6}(-[0-9]{2}){0,2}(T[0-2][0-9]:[0-5][0-9]:[0-6][0-9](\\.[0-9]{0,3})?)?(Z|[+-][01][0-9]:[0-5][0-9])?"]
}

fn side() -> impl Strategy<Value = f64> {
    prop_oneof![4 => 0.01..200.0_f64, 1 => any::<f64>()]
}

fn page() -> impl Strategy<Value = Page> {
    (text(), text(), (side(), side()), any::<bool>(), prop::collection::vec(any::<u8>(), 0..64))
        .prop_map(|(title, description, size, hidden, png)| Page { title, description, size, hidden, png })
}

fn custom() -> impl Strategy<Value = Custom> {
    let kind = prop::sample::select(vec![None, Some(CustomKind::Text), Some(CustomKind::Number), Some(CustomKind::Date), Some(CustomKind::YesNo)]);
    let value = prop_oneof![text(), any::<f64>().prop_map(|n| n.to_string()), any::<i32>().prop_map(|n| n.to_string()), date()];
    (prop_oneof![text(), "[aAbB]{0,2}"], kind, value)
}

fn all(root: &El) -> Vec<&El> {
    let mut found = vec![root];
    let mut at = 0;
    while let Some(el) = found.get(at).copied() {
        found.extend(el.elements());
        at += 1;
    }
    found
}

fn number(el: &El, name: &str) -> u32 {
    el.attr(name).unwrap().parse().unwrap()
}

/// What a slide says: its title, whether it is hidden, and that its picture is on the slide.
fn check_slide(root: &El, page: &Page) {
    let written = all(root).into_iter().find(|el| el.name == "a:t").unwrap().text();
    let expected: String = page.title.chars().map(|c| if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') { ' ' } else { c }).collect();
    assert_eq!(written, expected);
    assert_eq!(root.attr("show"), page.hidden.then_some("0"));
    let (place, size) = (all(root).into_iter().find(|el| el.name == "a:off").unwrap(), all(root).into_iter().find(|el| el.name == "a:ext").unwrap());
    assert!(number(size, "cx") >= 1 && number(size, "cy") >= 1);
    assert!(number(place, "x") + number(size, "cx") <= SLIDE_WIDTH && number(place, "y") + number(size, "cy") <= SLIDE_HEIGHT);
}

/// Every relationship leads to a part, and every part but the relationships is led to and parses.
fn check_package(package: &Package) {
    let parts: HashSet<&str> = package.parts().filter(|name| !name.ends_with(".rels")).collect();
    let mut reached = HashSet::new();
    for source in std::iter::once("/").chain(parts.iter().copied()) {
        for row in package.rels(source).unwrap().items {
            reached.insert(row.target.unwrap());
        }
    }
    assert_eq!(reached.iter().map(String::as_str).collect::<HashSet<_>>(), parts);
    for part in parts.iter().filter(|name| !name.ends_with(".png")) {
        parse(package.part(part).unwrap()).unwrap_or_else(|why| panic!("{part}: {why}"));
    }
}

fn check_custom(root: &El) {
    let mut names = HashSet::new();
    for (at, property) in root.elements().enumerate() {
        assert_eq!(property.attr("pid"), Some((at + 2).to_string().as_str()));
        assert!(names.insert(property.attr("name").unwrap().to_lowercase()), "two properties have one name");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 400, .. ProptestConfig::default() })]

    #[test]
    fn any_deck_reads_back(
        pages in prop::collection::vec(page(), 1..5),
        (title, author, created, last_printed) in (text(), prop::option::of(text()), prop::option::of(date()), prop::option::of(date())),
        custom in prop::collection::vec(custom(), 0..8),
    ) {
        let writable: Vec<&Page> =
            pages.iter().filter(|page| !page.png.is_empty() && [page.size.0, page.size.1].iter().all(|side| side.is_finite() && *side > 0.0)).collect();
        let properties = Properties {
            title: &title,
            author: author.as_deref(),
            created: created.as_deref(),
            last_printed: last_printed.as_deref(),
            custom: custom.iter().map(|(name, kind, value)| CustomProperty { name, kind: *kind, value }).collect(),
            exported_at: Some("2026-12-12T18:30:00Z"),
            ..Properties::default()
        };
        let mut deck = match Deck::new(writable.len(), &properties) {
            Ok(deck) => deck,
            Err(why) => {
                prop_assert!(writable.is_empty() && matches!(why, Error::NoSlides), "{}", why);
                return Ok(());
            }
        };
        // A slide that is refused leaves the deck as it was.
        for page in &pages {
            let made = deck.add(&Slide { title: &page.title, description: &page.description, size: page.size, hidden: page.hidden, png: &page.png });
            prop_assert_eq!(made.is_ok(), writable.iter().any(|kept| std::ptr::eq(*kept, page)));
        }
        let left_out = deck.properties_left_out().len();
        let bytes = deck.finish().unwrap();
        let package = Package::read(&bytes, &Limits::default()).unwrap();
        check_package(&package);
        for (number, page) in (1..).zip(&writable) {
            check_slide(&parse(package.part(&format!("/ppt/slides/slide{number}.xml")).unwrap()).unwrap(), page);
            prop_assert_eq!(package.part(&format!("/ppt/media/image{number}.png")).unwrap(), page.png.as_slice());
        }
        let written = package.part("/docProps/custom.xml").map(|part| parse(part).unwrap());
        prop_assert_eq!(written.as_ref().map_or(0, |root| root.elements().count()) + left_out, custom.len());
        if let Some(root) = &written {
            check_custom(root);
        }
    }
}
