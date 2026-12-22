use super::{ErrorKind, place};

#[test]
fn a_place_is_a_line_and_a_character_of_it() {
    let text = "<a>\n\u{e9}\u{e9}<b>".as_bytes();
    assert_eq!(place(text, 0), (1, 1));
    assert_eq!(place(text, 8), (2, 3));
    assert_eq!(place(text, 9_999), (2, 6), "past the end is the end");
}

#[test]
fn a_byte_order_mark_is_no_part_of_the_line() {
    assert_eq!(place("\u{feff}<a>".as_bytes(), 6), (1, 4));
}

/// The parser names the element that does not end, and a refusal stays short when that name is long.
#[test]
fn a_refusal_is_short_however_long_the_name_in_it_is() {
    for name in ["a".repeat(5_000), "\u{e9}\u{11}".repeat(5_000)] {
        let file = format!("<graphml><graph></{name}></graph></graphml>");
        let error = crate::read(file.as_bytes(), 1 << 24).unwrap_err();
        assert!(error.kind == ErrorKind::Damaged && error.words.contains("line 1"), "{error}");
        assert!(error.words.chars().count() <= 300, "{error}");
    }
}
