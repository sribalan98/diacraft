use super::*;

fn letters(text: &str) -> FontSlot {
    let mut counted = Letters::default();
    counted.add(text);
    counted.slot()
}

#[test]
fn the_script_type_most_letters_belong_to_wins_and_a_tie_goes_latin_then_asian() {
    let (latin, asian, complex) = ("ab", "\u{65E5}\u{672C}", "\u{0639}\u{0639}");
    assert_eq!(letters(""), FontSlot::Latin);
    assert_eq!(letters("123 ,."), FontSlot::Latin, "no letters");
    assert_eq!(letters(asian), FontSlot::Asian);
    assert_eq!(letters(complex), FontSlot::Complex);
    assert_eq!(letters(&format!("{latin}{asian}")), FontSlot::Latin, "a tie of Latin and Asian");
    assert_eq!(letters(&format!("{asian}{complex}")), FontSlot::Asian, "a tie of Asian and complex");
    assert_eq!(letters(&format!("{latin}{asian}{complex}")), FontSlot::Latin);
    assert_eq!(letters(&format!("a{asian}{complex}")), FontSlot::Asian);
    assert_eq!(letters(&format!("{complex}{complex}{asian}")), FontSlot::Complex);
}

#[test]
fn a_language_is_said_by_the_triplet_and_by_the_tag_where_the_triplet_cannot() {
    let said = |v: &str| said(v).map(|s| (s.language, s.script, s.country, s.rfc));
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(said("fr-FR"), Some((some("fr"), None, some("FR"), None)));
    assert_eq!(said("fr"), Some((some("fr"), None, None, None)));
    assert_eq!(said("sr-Latn-RS"), Some((some("sr"), some("Latn"), some("RS"), None)));
    assert_eq!(said("de-CH-1996"), Some((some("de"), None, some("CH"), some("de-CH-1996"))));
    assert_eq!(said("es-419"), Some((some("es"), None, None, some("es-419"))), "a region of digits is no country");
    assert_eq!(said("zh-yue"), Some((some("zh"), None, None, some("zh-yue"))));
    assert_eq!(said("x-none"), Some((some("zxx"), None, some("none"), None)));
    assert_eq!(said("ZXX"), Some((some("zxx"), None, some("none"), None)));
    assert_eq!(said(""), Some((some("zxx"), None, some("none"), None)));
    assert_eq!(said("x-private"), Some((None, None, None, some("x-private"))), "private use is the full tag alone");
    assert_eq!(said("1033"), None, "a number of the legacy XML is no tag");
    assert_eq!(said("d3 4"), None);
    assert_eq!(said(&"a".repeat(300)), None);
}

#[test]
fn the_drawing_s_declared_language_is_doc_lang_id_and_then_the_core_language() {
    use diacraft_doc::{Cell, CellName};
    let mut doc = Document::new_blank();
    assert!(declared(&doc).is_none(), "a drawing that says none declares none");
    std::sync::Arc::make_mut(&mut doc.props).language = Some("fr-FR".into());
    assert_eq!(declared(&doc).map(|t| t.to_string()).as_deref(), Some("fr-FR"));
    let doc_lang_id = |doc: &mut Document, text: &str| {
        std::sync::Arc::make_mut(&mut doc.sheet).cells.insert(CellName::new("DocLangID"), Cell::constant(Value::from_text(text)));
    };
    doc_lang_id(&mut doc, "de-de");
    assert_eq!(declared(&doc).map(|t| t.to_string()).as_deref(), Some("de-DE"), "DocLangID first, in canonical case");
    for passed_over in ["x-none", "zxx", "", "1033", "not a tag"] {
        doc_lang_id(&mut doc, passed_over);
        assert_eq!(declared(&doc).map(|t| t.to_string()).as_deref(), Some("fr-FR"), "{passed_over:?} says no language or is no tag");
    }
}

#[test]
fn a_default_graphic_style_is_made_of_the_roots_text_defaults_and_a_declared_language() {
    let mut doc = Document::new_blank();
    // No language: the root's paragraph defaults alone (centred, 1.2 lines to a line; before, none).
    assert_eq!(
        default_style(&doc).as_deref(),
        Some(
            r#"<style:default-style style:family="graphic"><style:paragraph-properties fo:text-align="center" fo:line-height="120%"/></style:default-style>"#
        )
    );
    std::sync::Arc::make_mut(&mut doc.props).language = Some("sr-Latn-RS".into());
    assert_eq!(
        default_style(&doc).as_deref(),
        Some(
            r#"<style:default-style style:family="graphic"><style:paragraph-properties fo:text-align="center" fo:line-height="120%"/><style:text-properties fo:language="sr" fo:script="Latn" fo:country="RS"/></style:default-style>"#
        )
    );
    std::sync::Arc::make_mut(&mut doc.props).language = Some("de-CH-1996".into());
    let made = default_style(&doc).unwrap_or_default();
    assert!(made.contains(r#"style:rfc-language-tag="de-CH-1996""#) && made.contains(r#"fo:language="de""#), "{made}");
}

#[test]
fn the_pairs_of_a_triplet_are_the_attributes_of_its_script_type() {
    let s = said("sr-Latn-RS").unwrap();
    let names: Vec<_> = pairs(&s, FontSlot::Asian).into_iter().map(|(_, local, value)| format!("{local}={value}")).collect();
    assert_eq!(names, ["language-asian=sr", "script-asian=Latn", "country-asian=RS"]);
    let rfc = said("de-CH-1996").unwrap();
    let names: Vec<_> = pairs(&rfc, FontSlot::Complex).into_iter().map(|(_, local, value)| format!("{local}={value}")).collect();
    assert_eq!(names, ["language-complex=de", "country-complex=CH", "rfc-language-tag-complex=de-CH-1996"]);
}

#[test]
fn a_text_of_letters_of_two_script_types_may_be_read_as_several_rows() {
    for (text, several) in [
        ("", false),
        ("one 1\ntwo", false),
        ("\u{5C71}\u{5DDD} 1", false),
        ("one\n\u{5C71}", true),
        ("\u{5E9}\u{5DC} \u{5C71}", true),
        ("\u{0441}\u{0432}one", false),
    ] {
        assert_eq!(may_be_read_as_several_rows(text), several, "{text:?}");
    }
}
