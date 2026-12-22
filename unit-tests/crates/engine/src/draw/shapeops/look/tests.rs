use super::*;

fn have(names: &[&str]) -> BTreeSet<CellName> {
    names.iter().map(|n| CellName::new(n)).collect()
}

fn cell(formula: &str) -> Cell {
    let mut c = Cell::with_formula(formula, Some(Value::from_text("7")));
    c.unit = Some(Arc::from("IN"));
    c
}

#[test]
fn a_formula_of_direct_cells_the_shape_has_is_kept_and_any_other_is_its_value() {
    let names = have(&["Width", "Height", "FillForegnd", "PinX"]);
    assert!(frozen(&cell("Width*0.5"), &names).is_none());
    assert!(frozen(&cell("THEMEVAL(\"FillColor\")"), &names).is_none());
    assert!(frozen(&cell("IF(Width>1,FillForegnd,2)"), &names).is_none());
    for naming_something_missing in ["Prop.Cost", "Sheet.4!PinX", "TheText", "Char.Size", "Geometry1.X1", "SHAPETEXT(TheText)", "Sheet.2!SHEETREF()"]
    {
        let constant = frozen(&cell(naming_something_missing), &names).unwrap_or_else(|| panic!("{naming_something_missing} is not portable"));
        assert_eq!(constant.value.as_ref().unwrap().text(), "7");
        assert_eq!(constant.unit.as_deref(), Some("IN"));
        assert!(constant.formula.text().is_none());
    }
}

#[test]
fn a_field_becomes_the_text_it_shows_and_the_markers_stay() {
    let text = Text {
        parts: vec![TextPart::Cp(1), TextPart::Chars(Arc::from("Page ")), TextPart::Fld { ix: 0, text: Arc::from("3") }],
        ..Default::default()
    };
    let flat = flattened(&text);
    assert_eq!(flat.parts.len(), 3);
    assert!(matches!(&flat.parts[0], TextPart::Cp(1)));
    assert!(matches!(&flat.parts[2], TextPart::Chars(c) if &**c == "3"));
}

#[test]
fn the_cells_copied_are_the_family_cells_and_not_the_ones_that_say_where_a_shape_is() {
    let names = copied_names();
    for wanted in ["FillForegnd", "FillPattern", "LinePattern", "LineWeight", "ShapeShdwShow", "GlowSize", "LeftMargin", "LayerMember"] {
        assert!(names.contains(&wanted), "{wanted}");
    }
    for not in ["PinX", "Width", "Angle", "BeginX", "EnableFillProps", "PageWidth"] {
        assert!(!names.contains(&not), "{not}");
    }
}
