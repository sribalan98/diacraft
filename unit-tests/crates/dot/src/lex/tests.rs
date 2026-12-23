use super::{html_length, numeral_length};

#[test]
fn a_numeral_is_the_longest_match() {
    for (text, length) in
        [("12", 2), ("-1.5x", 4), (".5", 2), ("1.", 2), ("1.2.3", 3), ("-.5-", 3), ("-", 0), (".", 0), ("-.", 0), ("", 0), ("x1", 0), ("--1", 0)]
    {
        assert_eq!(numeral_length(text.as_bytes()), length, "{text}");
    }
}

#[test]
fn an_html_string_ends_at_the_mark_that_balances_it() {
    for (text, length) in [
        ("<>", Some(2)),
        ("<a> b", Some(3)),
        ("<<b>x</b>>y", Some(10)),
        ("<<!-- > -->>", Some(12)),
        ("<<a t=\"x>y\">>", Some(13)),
        ("<<a t='>'>>", Some(11)),
        ("<it's>", Some(6)),
        ("<<a>", None),
        ("<<!-- x>", None),
        ("<<!-->>", None),
        ("<<a \">", None),
        ("<", None),
    ] {
        assert_eq!(html_length(text.as_bytes()), length, "{text}");
    }
}
