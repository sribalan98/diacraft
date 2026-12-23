use super::*;
use crate::Limits;
use diacraft_doc::PartRole;

#[test]
fn a_name_says_what_an_entry_is_for() {
    for (name, role) in [
        ("Thumbnails/thumbnail.png", PartRole::Thumbnail),
        ("Thumbnails/", PartRole::Other),
        ("Basic/Standard/Module1.xml", PartRole::MacroProject),
        ("Basic/", PartRole::MacroProject),
        ("Scripts/python/x.py", PartRole::MacroProject),
        ("META-INF/macrosignatures.xml", PartRole::MacroSignature),
        ("META-INF/documentsignatures.xml", PartRole::Signature),
        ("ObjectReplacements/Object 1", PartRole::ObjectReplacement),
        ("Object 1/content.xml", PartRole::ObjectFile),
        ("Object 12/", PartRole::ObjectFile),
        ("Object /content.xml", PartRole::Other),
        ("Object 1", PartRole::Other),
        ("Object x/y", PartRole::Other),
        ("Fonts/a.ttf", PartRole::Font),
        ("Configurations2/accelerator/current.xml", PartRole::Other),
        ("manifest.rdf", PartRole::Other),
        ("", PartRole::Other),
    ] {
        assert_eq!(odf_role_of(name), role, "{name:?}");
    }
}

pub(super) fn el(text: &str) -> El {
    diacraft_container::xml::parse(text.as_bytes()).expect("well-formed")
}

fn pair(k: &str, v: &str) -> (String, String) {
    (k.to_owned(), v.to_owned())
}

/// Attributes cost two items a pair and the bytes of both strings; none cost nothing; the sums saturate.
#[test]
fn attributes_cost_two_items_a_pair_and_the_bytes_of_both_strings() {
    assert_eq!(pairs_cost(&[]), (0, 0));
    assert_eq!(pairs_cost(&[pair("a", "bc"), pair("de", "")]), (4, 5));
    // A thousand pairs of 1 MiB each (the cap of an attribute is 1 MiB) are the sum, and no more than the sum.
    let long = "x".repeat(1 << 20);
    let many: Vec<(String, String)> = (0..1_000).map(|_| pair("k", &long)).collect();
    assert_eq!(pairs_cost(&many), (2_000, 1_000 * ((1 << 20) + 1)));
}

/// A charge is the items and the bytes in whole items, taken from the read's items before anything is made; a charge no room is left for is refused and takes nothing; the sum never
/// wraps.
#[test]
fn a_charge_is_items_and_whole_items_of_bytes_and_a_charge_past_the_room_is_refused() {
    let limits = Limits { max_items: 10, ..Limits::default() };
    let mut r = Reader::new(&limits);
    assert!(charge(&mut r, 3, 65).is_ok(), "3 items and 65 bytes, which are 2 items");
    assert_eq!(r.report.work.items, 5);
    assert!(charge(&mut r, 0, 1).is_ok(), "a byte is an item");
    assert_eq!(r.report.work.items, 6);
    assert!(charge(&mut r, 5, 0).is_err(), "5 more of the 4 left");
    assert_eq!(r.report.work.items, 6, "a refused charge takes nothing");
    assert!(charge(&mut r, usize::MAX, usize::MAX).is_err(), "saturates and is refused, never wraps to a small number");
    // Text is charged at nine eighths of its length, rounded up: 227 bytes are 256, the four items left.
    assert!(charge(&mut r, 0, 227).is_ok(), "the four left, in bytes");
}

/// A plain text element has no attribute and nothing but text; layout is white space between elements.
#[test]
fn a_plain_field_is_text_alone_and_layout_is_white_space() {
    assert_eq!(el("<a>x y</a>").plain_text().as_deref(), Some("x y"));
    assert_eq!(el("<a/>").plain_text().as_deref(), Some(""));
    assert_eq!(el("<a><![CDATA[c]]>d</a>").plain_text().as_deref(), Some("cd"));
    for not in [r#"<a k="v">x</a>"#, r#"<a xmlns:x="urn:x">x</a>"#, "<a>x<b/></a>", "<a><!--c-->x</a>"] {
        assert_eq!(el(not).plain_text(), None, "{not}");
    }
    assert!(is_layout(&Node::Text(" \n\t".to_owned())) && is_layout(&Node::Text(String::new())));
    assert!(!is_layout(&Node::Text(" x ".to_owned())) && !is_layout(&Node::Comment(" ".to_owned())));
}

/// Every field of `meta.xml` has a slot of its own in the array of those seen.
#[test]
fn every_field_has_a_slot_of_its_own() {
    let fields = [
        Field::Title,
        Field::Description,
        Field::Subject,
        Field::Keyword,
        Field::InitialCreator,
        Field::Creator,
        Field::CreationDate,
        Field::Date,
        Field::PrintDate,
        Field::Language,
    ];
    assert_eq!(fields.len(), Field::COUNT);
    let mut seen = [false; Field::COUNT];
    for f in fields {
        assert!(!std::mem::replace(&mut seen[f.slot()], true), "two fields in one slot");
    }
    assert!(seen.iter().all(|s| *s));
    assert_eq!(Field::of(Ns::Dc, "title").map(Field::slot), Some(0));
    assert!(Field::of(Ns::Meta, "title").is_none() && Field::of(Ns::Other, "title").is_none());
}
