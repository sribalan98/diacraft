use super::*;

fn attribute_of(value: &str) -> String {
    let mut out = Vec::new();
    attribute(&mut out, value);
    String::from_utf8(out).unwrap()
}

fn text_of(value: &str) -> String {
    let mut out = Vec::new();
    text(&mut out, value);
    String::from_utf8(out).unwrap()
}

#[test]
fn an_attribute_spells_each_special_character_as_a_reference_and_every_other_as_itself() {
    let cases = [
        ('&', "&amp;"),
        ('<', "&lt;"),
        ('"', "&quot;"),
        ('\n', "&#10;"),
        ('\r', "&#13;"),
        ('\t', "&#9;"),
        ('>', ">"),
        ('\'', "'"),
        (' ', " "),
        ('a', "a"),
        ('é', "é"),
        ('€', "€"),
        ('😀', "😀"),
    ];
    for (c, spelled) in cases {
        assert_eq!(attribute_of(&c.to_string()), spelled, "{c:?}");
    }
    assert_eq!(attribute_of("a&lt;\"b"), "a&amp;lt;&quot;b");
}

#[test]
fn text_spells_three_characters_and_a_carriage_return_as_references() {
    let cases = [
        ('&', "&amp;"),
        ('<', "&lt;"),
        ('>', "&gt;"),
        ('\r', "&#13;"),
        ('"', "\""),
        ('\'', "'"),
        ('\n', "\n"),
        ('\t', "\t"),
        ('é', "é"),
        ('😀', "😀"),
    ];
    for (c, spelled) in cases {
        assert_eq!(text_of(&c.to_string()), spelled, "{c:?}");
    }
    assert_eq!(text_of("a&amp;>b"), "a&amp;amp;&gt;b");
}

#[test]
fn a_spelling_is_appended_to_what_the_buffer_holds() {
    let mut out = b"v=".to_vec();
    attribute(&mut out, "<");
    text(&mut out, ">");
    assert_eq!(out, b"v=&lt;&gt;");
}

#[test]
fn the_length_of_a_character_is_the_length_of_its_attribute_spelling() {
    let lengths = [('&', 5), ('<', 4), ('"', 6), ('\n', 5), ('\r', 5), ('\t', 4), ('>', 1), ('a', 1), ('é', 2), ('€', 3), ('😀', 4)];
    for (c, length) in lengths {
        assert_eq!(attribute_char_len(c), length, "{c:?}");
    }
    for c in (0..=0x100).filter_map(char::from_u32).chain(['€', '\u{fffd}', '😀', char::MAX]) {
        assert_eq!(attribute_char_len(c), attribute_of(&c.to_string()).len(), "{c:?}");
    }
}

#[test]
fn a_minimal_attribute_leaves_line_breaks_and_tabs_as_they_are() {
    assert_eq!(minimal_attribute("&<>\"'\n\r\té"), "&amp;&lt;&gt;&quot;'\n\r\té");
    assert_eq!(minimal_attribute("&quot;"), "&amp;quot;");
    assert_eq!(minimal_attribute(""), "");
}

#[test]
fn minimal_text_leaves_quotes_and_line_breaks_as_they_are() {
    assert_eq!(minimal_text("&<>\"'\n\r\té"), "&amp;&lt;&gt;\"'\n\r\té");
    assert_eq!(minimal_text("&amp;"), "&amp;amp;");
    assert_eq!(minimal_text(""), "");
}
