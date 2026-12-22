use super::*;
use crate::xml::{XmlLimits, parse_with};
use std::borrow::Cow;

#[test]
fn the_scan_of_a_tag_counts_the_attributes_the_parser_reads_whatever_is_in_their_values() {
    let cases: [(&str, usize); 10] = [
        ("", 0),
        (" a=\"1\"", 1),
        (" a='1' b=\"2\"", 2),
        (" a = \"1\"\n\tb\t=\t'2'", 2),
        (" a=\"it's\" b='say \"x\"'", 2),
        (" a=\"x=y=z\" b=\"=\"", 2),
        (" a=\"\" b=''", 2),
        (" a=\"'\" b=\"1\"", 2),
        (" a=\"1\" b=\"unfinished", 1),
        (" a=1", 0),
    ];
    for (raw, want) in cases {
        assert_eq!(attribute_count(raw.as_bytes()), want, "{raw:?}");
    }
    // What the parser reads is what the scan counts, for a tag of a thousand attributes whose values are every awkward thing at once.
    let attrs: String = (0..1000).map(|i| format!(" a{i}=\"{}\"", ["'", "=", "='=", "", "&amp;'"][i % 5])).collect();
    let tree = parse_with(format!("<r{attrs}/>").as_bytes(), &XmlLimits::default()).unwrap();
    assert_eq!(attribute_count(attrs.as_bytes()), tree.attrs.len());
    assert_eq!((tree.attrs.len(), tree.attrs.capacity()), (1000, 1000), "made once, to the count");
}

#[test]
fn a_list_that_grows_holds_at_most_an_eighth_or_four_places_more_than_it_has() {
    let mut list: Vec<u64> = Vec::new();
    let mut moves = 0usize;
    let mut last = 0usize;
    for i in 0..200_000u64 {
        push_tight(&mut list, i);
        assert!(list.capacity() <= list.len() + (list.len() / 8).max(4), "{} entries in room for {}", list.len(), list.capacity());
        if list.capacity() != last {
            moves += 1;
            last = list.capacity();
        }
    }
    assert_eq!(list.len(), 200_000);
    assert!(list.iter().copied().eq(0..200_000), "nothing is lost or moved out of order by the growth");
    // An eighth is not a copy of the list for each push: the room is made a few score of times, not a hundred thousand.
    assert!(moves < 120, "{moves} times");
    // A list of one is room for four, as a vector makes.
    let mut small = Vec::new();
    push_tight(&mut small, 1u8);
    assert_eq!(small.capacity(), 4);
}

#[test]
fn line_ends_makes_one_string_of_the_size_it_ends_with_and_none_when_there_is_nothing_to_change() {
    assert!(matches!(line_ends(""), Cow::Borrowed("")));
    assert!(matches!(line_ends("a\nb"), Cow::Borrowed("a\nb")));
    for (text, expected) in [
        ("\r", "\n"),
        ("\r\n", "\n"),
        ("\n\r", "\n\n"),
        ("\r\r", "\n\n"),
        ("\r\r\n", "\n\n"),
        ("\r\n\r\n", "\n\n"),
        ("a\r\nb\rc\nd\r", "a\nb\nc\nd\n"),
        ("\u{4E00}\r\n\u{4E01}\r\u{4E02}", "\u{4E00}\n\u{4E01}\n\u{4E02}"),
    ] {
        match line_ends(text) {
            Cow::Owned(out) => assert_eq!((out.as_str(), out.capacity()), (expected, expected.len()), "{text:?}"),
            Cow::Borrowed(_) => panic!("{text:?} has a CR and is copied"),
        }
    }
}
