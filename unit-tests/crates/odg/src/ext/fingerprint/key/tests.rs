use super::super::*;
use diacraft_doc::SectionKey;

/// Every key's attribute names it back; a name that is no key of this build's is none.
#[test]
fn a_key_names_its_attribute_and_the_attribute_names_the_key() {
    let keys = [
        (Key::Text, "fp-text"),
        (Key::Name, "fp-name"),
        (Key::Master, "fp-master"),
        (Key::Section(SectionKey::new("Geometry", Some(0))), "fp-s-Geometry-0"),
        (Key::Section(SectionKey::new("User", None)), "fp-s-User"),
        (Key::Cell("EndArrow".to_owned()), "fp-c-EndArrow"),
        (Key::Cell("a b".to_owned()), "fp-c-a_20b"),
    ];
    for (key, attr) in keys {
        assert_eq!(key.attr(), attr);
        assert_eq!(Key::parse(attr), Some(key));
    }
    for not in ["", "fp-", "fp-future", "fp-c-", "fp-s-", "fp-s-Geometry-01", "fp-c-a b", "fp-text2", "text", "cells", "fp-fp-text"] {
        assert_eq!(Key::parse(not), None, "{not}");
    }
}

#[test]
fn a_text_is_its_characters_and_the_shown_text_of_its_fields_and_no_marker() {
    use diacraft_doc::TextPart;
    let text = diacraft_doc::Text {
        parts: vec![
            TextPart::Cp(1),
            TextPart::Chars("Hi".into()),
            TextPart::Pp(2),
            TextPart::Chars("\nthere ".into()),
            TextPart::Fld { ix: 0, text: "3".into() },
            TextPart::Tp(1),
        ],
        ..Default::default()
    };
    assert_eq!(plain_of(&text), "Hi\nthere 3");
    assert_ne!(text_fp("Hi"), text_fp("Hi "));
    assert_eq!(text_fp(""), text_fp(""));
}
