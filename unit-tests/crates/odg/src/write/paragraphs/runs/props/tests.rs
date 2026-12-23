use super::super::*;
use crate::write::paragraphs::runs::tests::*;

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

#[test]
fn a_paragraph_row_is_the_attributes_the_specification_gives_its_cells() {
    for (align, word) in [(0.0, "left"), (1.0, "center"), (2.0, "right"), (3.0, "justify")] {
        assert_eq!(one(true, "HorzAlign", number(align)).unwrap(), [format!("Fo.text-align={word}")], "{align}");
    }
    assert_eq!(one(true, "HorzAlign", number(4.0)).unwrap(), ["Fo.text-align=justify", "Fo.text-align-last=justify"]);
    assert!(
        one(true, "HorzAlign", number(5.0)).is_err()
            && one(true, "HorzAlign", number(-1.0)).is_err()
            && one(true, "HorzAlign", words("left")).is_err()
    );
    assert_eq!(one(true, "Flags", number(0.0)).unwrap(), ["Style.writing-mode=lr-tb"]);
    assert_eq!(one(true, "Flags", number(1.0)).unwrap(), ["Style.writing-mode=rl-tb"]);
    assert!(one(true, "Flags", number(2.0)).is_err() && one(true, "Flags", words("x")).is_err());
    for (cell, local) in [
        ("IndLeft", "margin-left"),
        ("IndRight", "margin-right"),
        ("IndFirst", "text-indent"),
        ("SpBefore", "margin-top"),
        ("SpAfter", "margin-bottom"),
    ] {
        assert_eq!(one(true, cell, number(0.5)).unwrap(), [format!("Fo.{local}=0.5in")], "{cell}");
        assert!(one(true, cell, words("wide")).is_err(), "{cell}");
    }
    // The line spacing: a negative number is a share of the line (a factor), zero is the normal height, a positive number is a length.
    assert_eq!(one(true, "SpLine", number(-1.2)).unwrap(), ["Fo.line-height=120%"]);
    assert_eq!(one(true, "SpLine", number(-1.0)).unwrap(), ["Fo.line-height=100%"]);
    assert_eq!(one(true, "SpLine", number(0.0)).unwrap(), ["Fo.line-height=normal"]);
    assert_eq!(one(true, "SpLine", number(0.2)).unwrap(), ["Fo.line-height=0.2in"]);
    assert!(one(true, "SpLine", words("x")).is_err());
    // A list's row: the indents are the list's, and the other margins are the paragraph's still.
    let bullet = [
        ("Bullet", number(1.0)),
        ("IndLeft", number(0.5)),
        ("IndFirst", number(-0.25)),
        ("IndRight", number(0.1)),
        ("SpBefore", number(0.2)),
        ("SpAfter", number(0.3)),
    ];
    let props = row_props(&row(&bullet), true, &palette).unwrap().unwrap();
    assert!(props.bullet);
    assert_eq!(sorted(shown(&props)), ["Fo.margin-bottom=0.3in", "Fo.margin-right=0.1in", "Fo.margin-top=0.2in"]);
    // A row of the list's own cells alone writes nothing, and is a list's all the same.
    let only = row_props(&row(&[("Bullet", number(1.0)), ("BulletStr", words("-"))]), true, &palette).unwrap().unwrap();
    assert!(only.bullet && !only.writes());
    let plain = row_props(&row(&[("Bullet", number(0.0))]), true, &palette).unwrap().unwrap();
    assert!(!plain.bullet && !plain.writes());
    assert!(row_props(&row(&[]), true, &palette).unwrap().is_none(), "a row with no cell is no row");
    assert!(one(true, "Mystery", number(1.0)).is_err());
}

#[test]
fn a_character_row_of_case_position_spacing_scale_and_faces_is_the_attributes_the_specification_gives() {
    for (case, word) in [(0.0, "none"), (1.0, "uppercase"), (2.0, "capitalize")] {
        assert_eq!(one(false, "Case", number(case)).unwrap(), [format!("Fo.text-transform={word}")]);
    }
    assert!(one(false, "Case", number(3.0)).is_err());
    for (pos, word) in [(0.0, "0%"), (1.0, "super"), (2.0, "sub")] {
        assert_eq!(one(false, "Pos", number(pos)).unwrap(), [format!("Style.text-position={word}")]);
    }
    assert!(one(false, "Pos", number(3.0)).is_err());
    assert_eq!(one(false, "Letterspace", number(0.0)).unwrap(), ["Fo.letter-spacing=normal"]);
    assert_eq!(one(false, "Letterspace", number(0.01)).unwrap(), ["Fo.letter-spacing=0.01in"]);
    assert_eq!(one(false, "Letterspace", number(-0.01)).unwrap(), ["Fo.letter-spacing=-0.01in"]);
    assert!(one(false, "Letterspace", words("wide")).is_err());
    assert_eq!(one(false, "FontScale", number(1.5)).unwrap(), ["Style.text-scale=150%"]);
    assert_eq!(one(false, "FontScale", number(0.5)).unwrap(), ["Style.text-scale=50%"]);
    assert!(
        one(false, "FontScale", number(0.0)).is_err()
            && one(false, "FontScale", number(-1.0)).is_err()
            && one(false, "FontScale", words("x")).is_err()
    );
    assert!(one(false, "Mystery", number(1.0)).is_err());
    // The faces are named, and write no attribute of their own.
    let faces = row_props(&row(&[("Font", words("Arial")), ("AsianFont", words("SimSun")), ("ComplexScriptFont", words("Tahoma"))]), false, &palette)
        .unwrap()
        .unwrap();
    assert!(faces.ops.is_empty() && faces.writes());
    let mut got = faces.faces.clone();
    got.sort();
    assert_eq!(got, [("font-name", "Arial".to_owned()), ("font-name-asian", "SimSun".to_owned()), ("font-name-complex", "Tahoma".to_owned())]);
}

#[test]
fn a_font_is_a_family_and_a_number_is_a_place_in_a_table_the_file_has_none_of() {
    // The engine copies the document's own font (0) into the rows it makes: no face is named for it, and a row of nothing else writes nothing.
    let props =
        row_props(&row(&[("Font", number(0.0)), ("AsianFont", number(0.0)), ("ComplexScriptFont", number(0.0))]), false, &palette).unwrap().unwrap();
    assert!(props.faces.is_empty() && !props.writes());
    // A family is named; a place past 0 has nothing to be looked up in.
    let props = row_props(&row(&[("Font", words("Arial")), ("AsianFont", number(0.0))]), false, &palette).unwrap().unwrap();
    assert_eq!(props.faces, [("font-name", "Arial".to_owned())]);
    for cell in ["Font", "AsianFont", "ComplexScriptFont"] {
        assert!(one(false, cell, number(3.0)).is_err(), "{cell}");
    }
}
