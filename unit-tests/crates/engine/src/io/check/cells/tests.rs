use super::*;

#[test]
fn a_multiplication_by_one_and_blanks_and_case_are_forms_of_one_formula() {
    assert_eq!(same_formula("Width*1", "Width"), Same::InAnotherForm);
    assert_eq!(same_formula("Width * 1", "WIDTH"), Same::InAnotherForm);
    assert_eq!(same_formula("Width*0.5", "Width*0.5"), Same::Exactly);
    // The one that is a factor of ten, of one and a half, or a name is not one.
    assert_eq!(same_formula("Width*10", "Width"), Same::No);
    assert_eq!(same_formula("Width*1.5", "Width"), Same::No);
    assert_eq!(same_formula("Width*1X", "Width"), Same::No);
    assert_eq!(same_formula("Width*0", "0"), Same::No, "a formula that is a constant in disguise is not the constant: it is lost");
    assert_eq!(same_formula("RGB(255,0,0)", "#ff0000"), Same::No);
    assert_eq!(canonical("Sheet.1!Width*1"), "SHEET.1!WIDTH");
    assert_eq!(canonical("Width*1+Height*1"), "WIDTH+HEIGHT");
}

#[test]
fn a_number_is_one_value_in_any_form_and_a_colour_in_any_spelling() {
    assert_eq!(same_value(Tables::default(), ValueKind::Length, "2", "2.0"), Same::InAnotherForm);
    assert_eq!(same_value(Tables::default(), ValueKind::Length, "2", "2.0000000001"), Same::InAnotherForm);
    assert_eq!(same_value(Tables::default(), ValueKind::Length, "2", "2.001"), Same::No);
    assert_eq!(same_value(Tables::default(), ValueKind::Scalar, "TRUE", "1"), Same::InAnotherForm);
    assert_eq!(same_value(Tables::default(), ValueKind::Color, "#ff0000", "#FF0000"), Same::InAnotherForm);
    assert_eq!(same_value(Tables::default(), ValueKind::Color, "2", "#ff0000"), Same::InAnotherForm, "the palette's red is red");
    assert_eq!(same_value(Tables::default(), ValueKind::Color, "2", "#00ff00"), Same::No);
    assert_eq!(same_value(Tables::default(), ValueKind::Text, "a", "a"), Same::Exactly);
    assert_eq!(same_value(Tables::default(), ValueKind::Text, "a", "b"), Same::No);
    assert_eq!(same_value(Tables::default(), ValueKind::Length, "", "0"), Same::InAnotherForm, "what nothing gives a length is 0");
}

/// A document whose colour table holds `IX` 30 twice (the first is the one `Document::color` finds), `IX` 31 with an `RGB` that is no colour, and `IX` 32; and whose font table holds `Arial` with
/// `ID` 5, `Noto Sans` with `ID` 5 again, and `Mono` with no `ID`.
pub(super) fn tabled() -> Document {
    let mut doc = Document::new_blank();
    doc.colors = std::sync::Arc::new(vec![
        diacraft_doc::ColorEntry { ix: 30, rgb: "#102030".into() },
        diacraft_doc::ColorEntry { ix: 30, rgb: "#ffffff".into() },
        diacraft_doc::ColorEntry { ix: 31, rgb: "not a colour".into() },
        diacraft_doc::ColorEntry { ix: 32, rgb: "#405060".into() },
    ]);
    let face = |name: &str, id: Option<&str>| diacraft_doc::FaceName {
        name_u: name.into(),
        raw: id.map_or_else(diacraft_doc::RawAttrs::new, |id| diacraft_doc::RawAttrs::from_pairs([("ID", id)])),
        ext: Default::default(),
    };
    std::sync::Arc::make_mut(&mut doc.fonts).extend([face("Arial", Some("5")), face("Noto Sans", Some("5")), face("Mono", None)]);
    doc
}

#[test]
fn a_colour_table_answers_what_the_document_does_for_every_index() {
    let doc = tabled();
    let table = ColourTable::of(&doc);
    for index in [-1_i64, 0, 2, 23, 24, 29, 30, 31, 32, 33, 253, 100_000, 5_000_000_000] {
        let want = doc.color(index).map(|c| [c.r, c.g, c.b, c.a]);
        let got = diacraft_color::fixed_color(index).or_else(|| table.colour(index)).map(|c| [c.r, c.g, c.b, c.a]);
        assert_eq!(got, want, "index {index}");
    }
    assert_eq!(colour_of(Some(&table), " 30 "), Some([0x10, 0x20, 0x30, 0xff]), "the first entry of an IX is the colour");
    assert_eq!(colour_of(Some(&table), "31"), None, "an RGB that is no colour names none, as the document's answer");
    assert_eq!(colour_of(Some(&table), "#405060"), Some([0x40, 0x50, 0x60, 0xff]));
    assert_eq!(colour_of(None, "30"), None, "past the palette a text names a colour only through a table");
    assert_eq!(colour_of(None, "2"), colour_of(Some(&table), "2"), "the palette needs no table");
}

#[test]
fn a_comparison_reads_a_table_only_for_a_text_that_is_a_number_the_table_could_answer() {
    let none = Needs::default();
    // The same text, and two defaults, are decided before any table is read.
    assert_eq!(needs(ValueKind::Font, "5", "5"), none);
    assert_eq!(needs(ValueKind::Font, "", "0"), none);
    assert_eq!(needs(ValueKind::Color, "30", "30"), none);
    // A face by its number: each side that is a number. A name needs none.
    assert_eq!(needs(ValueKind::Font, "5", "Arial"), Needs { faces: (true, false), ..none });
    assert_eq!(needs(ValueKind::Font, "Arial", "2"), Needs { faces: (false, true), ..none });
    assert_eq!(needs(ValueKind::Font, "Arial", "Mono"), none);
    // A colour by its index past the palette; the palette and a colour written out need none.
    assert_eq!(needs(ValueKind::Color, "30", "#ff0000"), Needs { colours: (true, false), ..none });
    assert_eq!(needs(ValueKind::Color, "#ff0000", " 31"), Needs { colours: (false, true), ..none });
    assert_eq!(needs(ValueKind::Color, "2", "23"), none);
    assert_eq!(needs(ValueKind::Color, "24", "23"), Needs { colours: (true, false), ..none });
    // No other kind reads one.
    assert_eq!(needs(ValueKind::Length, "30", "31"), none);
    assert_eq!(needs(ValueKind::Scalar, "5", "6"), none);
    // And the answer with the tables is the cell's: two numbers of one face, one colour in two spellings.
    let doc = tabled();
    let (faces, colours) = (FaceTable::of(&doc), ColourTable::of(&doc));
    let tables = Tables { faces: (Some(&faces), Some(&faces)), colours: (Some(&colours), Some(&colours)) };
    assert_eq!(same_value(tables, ValueKind::Font, "5", "0"), Same::InAnotherForm, "ID 5 and place 0 are one face");
    assert_eq!(same_value(tables, ValueKind::Font, "5", "2"), Same::No);
    assert_eq!(same_value(tables, ValueKind::Color, "30", "#102030"), Same::InAnotherForm);
    assert_eq!(same_value(tables, ValueKind::Color, "30", "32"), Same::No);
    assert_eq!(
        same_value(Tables::default(), ValueKind::Color, "30", "#102030"),
        Same::No,
        "with no table the index names no colour: the texts differ"
    );
}

#[test]
fn a_cell_that_differs_is_told_in_the_class_of_its_place() {
    assert_eq!(class_of(None, "PinX"), Class::Geometry);
    assert_eq!(class_of(Some("Geometry"), "X"), Class::Geometry);
    assert_eq!(class_of(None, "FillForegnd"), Class::StyleContent);
    assert_eq!(class_of(None, "LinePattern"), Class::StyleContent);
    assert_eq!(class_of(None, "BeginArrow"), Class::LineEnds);
    assert_eq!(class_of(Some("FillGradient"), "GradientStopColor"), Class::Gradients);
    assert_eq!(class_of(Some("Character"), "Size"), Class::TextFormatting);
    assert_eq!(class_of(Some("User"), "Value"), Class::UserCells);
    assert_eq!(class_of(Some("Hyperlink"), "Address"), Class::Hyperlinks);
    assert_eq!(class_of(None, "PageWidth"), Class::Pages);
    assert_eq!(class_of(None, "NoSuchCell"), Class::ShapeAttributes);
}
