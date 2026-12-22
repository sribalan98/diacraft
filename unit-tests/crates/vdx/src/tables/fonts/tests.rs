use super::*;

#[test]
fn a_font_number_is_looked_up_in_the_newer_table_first() {
    let mut fonts = Fonts::default();
    fonts.faces.insert(4, Arc::from("Sans"));
    fonts.entries.insert(4, Arc::from("Mono"));
    fonts.entries.insert(6, Arc::from("Text"));
    assert_eq!(fonts.of("Font", "4"), FontOf::Named(Arc::from("Sans")));
    assert_eq!(fonts.of("Font", " 6 "), FontOf::Named(Arc::from("Text")));
    assert_eq!(fonts.of("Font", "0"), FontOf::Zero);
    for unknown in ["9", "-1", "4294967296"] {
        assert_eq!(fonts.of("Font", unknown), FontOf::Unknown, "{unknown}");
    }
    for text in ["Serif", "4.5", ""] {
        assert_eq!(fonts.of("Font", text), FontOf::Text, "{text:?}");
    }
}

#[test]
fn a_zero_is_looked_up_in_font_and_in_no_other_font_cell() {
    let mut fonts = Fonts::default();
    fonts.entries.insert(0, Arc::from("Old"));
    assert_eq!(fonts.of("Font", "0"), FontOf::Named(Arc::from("Old")), "the table of 2002 has an entry 0");
    fonts.faces.insert(0, Arc::from("Mono"));
    assert_eq!(fonts.of("Font", " 0 "), FontOf::Named(Arc::from("Mono")), "the newer table wins");
    for cell in ["AsianFont", "ComplexScriptFont", "BulletFont"] {
        assert_eq!(fonts.of(cell, "0"), FontOf::Zero, "{cell}");
        assert_eq!(fonts.named(cell, 0), None, "{cell}");
    }
    fonts.faces.insert(4, Arc::from("Sans"));
    for cell in ["Font", "AsianFont", "ComplexScriptFont", "BulletFont"] {
        assert_eq!(fonts.named(cell, 4).map(|name| &**name), Some("Sans"), "{cell}");
    }
    assert_eq!(Fonts::default().of("Font", "0"), FontOf::Zero, "no table has an entry 0");
}
