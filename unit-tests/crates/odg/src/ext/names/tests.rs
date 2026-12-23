use super::*;

#[test]
fn a_name_escapes_to_an_ncname_and_back() {
    for name in ["PinX", "Row_1", "a.b", "a-b", "x y", "é", "", "_", "__", "Prop.Row_2", "日本", "\u{1F600}", "a\u{0}b"] {
        let e = escape(name);
        assert!(e.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'), "{name:?} -> {e}");
        assert_eq!(unescape(&e).as_deref(), Some(name), "{name:?} -> {e}");
    }
    assert_eq!(escape("PinX"), "PinX");
    assert_eq!(escape("_"), "_5F");
    assert_eq!(escape("a.b"), "a_2Eb");
    assert_eq!(escape("é"), "_C3_A9");
}

#[test]
fn text_that_is_not_an_escaped_name_is_none() {
    for bad in ["a b", "a-b", "a.b", "_", "_4", "_4g", "_c3", "é", "_C3"] {
        assert_eq!(unescape(bad), None, "{bad}");
    }
}

#[test]
fn a_section_names_its_attribute_and_the_attribute_names_the_section() {
    let cases = [
        (SectionKey::new("Geometry", Some(0)), "s-Geometry-0"),
        (SectionKey::new("Geometry", Some(12)), "s-Geometry-12"),
        (SectionKey::new("User", None), "s-User"),
        (SectionKey::new("My.Section", None), "s-My_2ESection"),
    ];
    for (key, attr) in cases {
        assert_eq!(section_attr(&key), attr);
        assert_eq!(section_of_attr(attr), Some(key));
        assert!(owned(attr));
    }
    for not in ["s-", "s", "s-Geometry-01", "s-Geometry-x", "s-a-b-c", "s-a b", "cells2", "fp-cells", "links", "version"] {
        assert_eq!(section_of_attr(not), None, "{not}");
    }
}

#[test]
fn the_writer_owns_what_it_writes_and_keeps_every_other_name() {
    for yes in [
        "version",
        "id",
        "name",
        "name-u",
        "master",
        "master-shape",
        "cells",
        "text",
        "gone",
        "vsdx",
        "foreign",
        "s-User",
        "fp-text",
        "fp-format",
        "fp-vsdx",
        "fp-foreign",
        "text-end",
        "fp-name",
        "fp-master",
        "fp-s-Geometry-0",
        "fp-c-EndArrow",
    ] {
        assert!(owned(yes), "{yes}");
    }
    for no in ["links", "filled", "glue", "face", "fp-cells", "fp-", "fp-future", "future", ""] {
        assert!(!owned(no), "{no}");
    }
}

#[test]
fn a_gone_token_names_what_it_names() {
    let tokens = [
        Gone::Cell("PinX".to_owned()),
        Gone::Cell("a b".to_owned()),
        Gone::Section(SectionKey::new("Geometry", Some(2))),
        Gone::Section(SectionKey::new("User", None)),
        Gone::Name,
        Gone::NameU,
        Gone::Text,
    ];
    for t in tokens {
        assert_eq!(Gone::parse(&t.token()), Some(t.clone()), "{t:?}");
    }
    for bad in ["", "c.", "s.User", "s.User.01", "x", "c.a b", "s._.0", "s..0"] {
        assert_eq!(Gone::parse(bad), None, "{bad}");
    }
}
