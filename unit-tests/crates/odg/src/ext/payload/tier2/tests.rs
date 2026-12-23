use super::super::*;
use crate::ext::payload::tests::glue;
use crate::limits::Limits;

/// An attribute value is written up to what the file's attribute holds and refused past it, in words.
#[test]
fn a_value_of_the_most_item_bytes_is_encoded_and_one_byte_more_is_refused() {
    let named = |n: usize| Tier2 { name: Some("a".repeat(n)), ..Tier2::default() };
    assert!(matches!(encode(&named(MOST_ITEM_BYTES)), Ok(Some(_))));
    assert!(encode(&named(MOST_ITEM_BYTES + 1)).is_err());
}

/// The place an end glued to a connector was written at rides in its token, and reads back.
#[test]
fn the_place_of_an_end_glued_to_a_connector_rides_in_its_token() {
    let mut g = glue(false, 6);
    g.at = (3_000_000, -6_020_000);
    let t = Tier2 { connects: vec![g.clone()], ..Tier2::default() };
    let attrs = encode(&t).unwrap().unwrap();
    let (_, text) = attrs.iter().find(|(name, _)| name == names::CONNECTS).expect("the attribute");
    assert_eq!(text, "e6:101:12:Connections_2EX2:3000000:-6020000");
    assert_eq!(decode_free(&Limits::default(), 1_000, &attrs).unwrap().0.connects, vec![g]);
    // One number of the place is no place.
    let pairs = vec![(names::CONNECTS.to_owned(), "e6:101:12:Connections_2EX2:3000000".to_owned())];
    assert!(decode_free(&Limits::default(), 1_000, &pairs).unwrap().0.connects.is_empty());
}

/// The line break that ends the text is one attribute with one value; another value of it says nothing.
#[test]
fn the_line_break_that_ends_the_text_is_written_and_read_back() {
    let t = Tier2 { text_end: true, ..Tier2::default() };
    let attrs = encode(&t).unwrap().unwrap();
    assert!(attrs.contains(&(names::TEXT_END.to_owned(), "lf".to_owned())), "{attrs:?}");
    assert_eq!(decode_free(&Limits::default(), 1_000, &attrs).unwrap().0, t);
    for other in ["", "crlf", "LF", "1"] {
        let pairs = vec![(names::TEXT_END.to_owned(), other.to_owned())];
        assert!(!decode_free(&Limits::default(), 1_000, &pairs).unwrap().0.text_end, "{other:?}");
    }
}
