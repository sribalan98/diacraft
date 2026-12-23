use super::*;

fn chars(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

fn field(s: &str) -> TextPart {
    TextPart::Fld { ix: 0, text: Arc::from(s) }
}

fn text(parts: Vec<TextPart>) -> Text {
    Text { parts, ..Default::default() }
}

/// One line break ends a text, whatever stands for it: a line feed, a carriage return, or both; the markup shows the characters before it, each line break as a line feed.
#[test]
fn the_markup_shows_a_text_without_the_one_line_break_that_ends_it() {
    let cases = [
        ("a\n", Some("a")),
        ("a\n\n", Some("a\n")),
        ("a\r\n", Some("a")),
        ("a\r", Some("a")),
        ("a\r\nb\rc\n", Some("a\nb\nc")),
        ("\n\n", Some("\n")),
        ("a", None),
        ("a\nb", None),
        ("\n", None),
        ("", None),
    ];
    for (whole, wanted) in cases {
        let t = text(vec![chars(whole)]);
        assert_eq!(shown(Some(&t)).as_deref(), wanted, "{whole:?}");
        assert_eq!(ends(Some(&t)), whole.ends_with(['\n', '\r']), "{whole:?}");
        if let Some(wanted) = wanted {
            assert!(left_out(Some(&t), wanted) && !left_out(Some(&t), whole), "{whole:?}");
        }
    }
    assert!(!ends(None) && shown(None).is_none() && !left_out(None, ""));
}

/// The last character decides, in whichever part it is: a marker of a run and a field that shows nothing after it are no characters.
#[test]
fn the_part_that_shows_the_last_character_says_whether_a_line_break_ends_the_text() {
    assert!(ends(Some(&text(vec![chars("a\n"), TextPart::Cp(1), field(""), chars("")]))));
    assert!(ends(Some(&text(vec![chars("a"), field("b\n")]))), "a field that shows a line break last");
    assert!(!ends(Some(&text(vec![chars("a\n"), field("b")]))));
    assert!(!ends(Some(&text(vec![TextPart::Cp(1)]))));
    assert_eq!(shown(Some(&text(vec![chars("a"), TextPart::Cp(1), field("7"), chars("\n")]))).as_deref(), Some("a7"));
}

/// The plain text of a new shape has no paragraph for the last line break, and one of nothing but a line break is one empty line.
#[test]
fn the_plain_text_written_leaves_the_last_line_break_out() {
    for (plain, wanted) in [("a\n", "a"), ("a\r\n", "a"), ("a\n\n", "a\n"), ("a\nb", "a\nb"), ("\n", ""), ("", "")] {
        assert_eq!(written(plain.to_owned()), wanted, "{plain:?}");
    }
}

/// The text rebuilt is the text the reader makes: the characters and, where the data says so, the line break after them.
#[test]
fn the_text_rebuilt_has_the_line_break_of_the_data() {
    assert_eq!(rebuilt("a", false).unwrap().parts, [chars("a")]);
    assert_eq!(rebuilt("a", true).unwrap().parts, [chars("a\n")]);
    assert_eq!(rebuilt("", true).unwrap().parts, [chars("\n")]);
    assert!(rebuilt("", false).is_none());
}

/// The line break joins the characters that end the text, and is a part of its own after a field or a marker.
#[test]
fn a_line_break_is_added_after_the_last_part() {
    let cases = [
        (vec![chars("a")], vec![chars("a\n")]),
        (vec![chars("a"), field("7")], vec![chars("a"), field("7"), chars("\n")]),
        (vec![chars("a"), TextPart::Cp(1)], vec![chars("a"), TextPart::Cp(1), chars("\n")]),
        (vec![], vec![chars("\n")]),
    ];
    for (parts, wanted) in cases {
        let mut t = text(parts);
        add(&mut t);
        assert_eq!(t.parts, wanted);
    }
}
