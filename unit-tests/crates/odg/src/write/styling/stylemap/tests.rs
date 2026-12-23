use diacraft_doc::Value;

use super::*;

pub(super) fn val(text: &str) -> CellVal {
    CellVal { text: text.to_owned(), number: text.parse().ok(), unit: None }
}

#[test]
fn a_line_pattern_of_the_table_is_a_dash_in_the_form_the_cap_draws_and_no_other_number_is_one() {
    let named = |n: &str, cap: Option<f64>| {
        let edit = StyleEdit { line: cap.map(|c| vec![("LineCap", c)]).unwrap_or_default(), ..StyleEdit::default() };
        ops_for("LinePattern", Some(&val(n)), &edit).map(|ops| ops.into_iter().find(|o| o.local == "stroke-dash").map(|o| o.val))
    };
    let dash = |name: &str| Ok(Some(Val::Text(name.to_owned())));
    for n in 2..=23u32 {
        assert_eq!(named(&n.to_string(), None), dash(&format!("DiaCraft_20_dash_20_{n}")), "no cap known is the round form");
        assert_eq!(named(&n.to_string(), Some(0.0)), dash(&format!("DiaCraft_20_dash_20_{n}")), "round");
        assert_eq!(named(&n.to_string(), Some(2.0)), dash(&format!("DiaCraft_20_dash_20_{n}")), "a projecting cap draws the round form too");
        assert_eq!(named(&n.to_string(), Some(1.0)), dash(&format!("DiaCraft_20_dash_20_{n}_20_flat")), "flat");
    }
    // 0 and 1 are the line's own (no dash), and a number the table has no row for is refused in words, and so is a cell that holds no number.
    assert_eq!(named("0", None), Ok(None));
    assert_eq!(named("1", None), Ok(None));
    for bad in ["24", "254", "2.5", "-1", "1e9"] {
        assert!(named(bad, None).unwrap_err().contains("not 0 to 23"), "{bad}");
    }
    let words = CellVal { text: "x".to_owned(), number: None, unit: None };
    assert!(ops_for("LinePattern", Some(&words), &StyleEdit::default()).unwrap_err().contains("not a number"));
}

#[test]
fn each_page_cell_is_its_own_attribute_of_the_layout_and_an_orientation_is_one_of_two_words() {
    for (cell, ns, local) in [
        ("PageWidth", Ns::Fo, "page-width"),
        ("PageHeight", Ns::Fo, "page-height"),
        ("PageLeftMargin", Ns::Fo, "margin-left"),
        ("PageRightMargin", Ns::Fo, "margin-right"),
        ("PageTopMargin", Ns::Fo, "margin-top"),
        ("PageBottomMargin", Ns::Fo, "margin-bottom"),
        ("PrintPageOrientation", Ns::Style, "print-orientation"),
    ] {
        let value = if cell == "PrintPageOrientation" { val("1") } else { val("2") };
        let ops = page_ops(&[(cell, Some(value))]).unwrap();
        assert_eq!(ops.iter().map(|o| (o.ns, o.local, o.prop)).collect::<Vec<_>>(), [(ns, local, 3)], "{cell}");
    }
    let orientation = |v: &str| page_ops(&[("PrintPageOrientation", Some(val(v)))]).map(|ops| ops[0].val.clone());
    assert_eq!(orientation("1"), Ok(Val::Text("portrait".into())));
    assert_eq!(orientation("2"), Ok(Val::Text("landscape".into())));
    assert!(orientation("3").is_err() && orientation("0").is_err());
    // A margin that is gone is removed, and a page with no size is refused.
    assert_eq!(page_ops(&[("PageTopMargin", None)]).unwrap()[0].val, Val::Remove);
    assert!(page_ops(&[("PageWidth", None)]).is_err() && page_ops(&[("PageHeight", None)]).is_err());
}

/// The shadow: visible or hidden, its colour, opacity and offset (y down in the file, up in the cell); a type of 1 only beside a visible shadow, any other is carried.
#[test]
fn the_cells_of_a_shadow_are_its_attributes() {
    let val = |text: &str| CellVal { text: text.to_owned(), number: text.parse().ok(), unit: None };
    let edit = StyleEdit::default();
    let one =
        |cell: &'static str, v: &str| ops_for(cell, Some(&val(v)), &edit).map(|ops| ops.into_iter().map(|o| (o.local, o.val)).collect::<Vec<_>>());
    assert_eq!(one("ShdwPattern", "1"), Ok(vec![("shadow", Val::Text("visible".into()))]));
    assert_eq!(one("ShdwPattern", "0"), Ok(vec![("shadow", Val::Text("hidden".into()))]));
    assert!(one("ShdwPattern", "2").is_err());
    assert_eq!(one("ShdwForegnd", "#AA0000"), Ok(vec![("shadow-color", Val::Text("#aa0000".into()))]));
    assert_eq!(one("ShdwForegndTrans", "0.45"), Ok(vec![("shadow-opacity", Val::Text("55%".into()))]));
    assert_eq!(one("ShapeShdwOffsetX", "0.1"), Ok(vec![("shadow-offset-x", Val::Length(0.1))]));
    assert_eq!(one("ShapeShdwOffsetY", "0.1"), Ok(vec![("shadow-offset-y", Val::Length(-0.1))]));
    assert_eq!(one("ShapeShdwOffsetY", "0"), Ok(vec![("shadow-offset-y", Val::Length(0.0))]), "never minus zero");
    assert!(one("ShapeShdwType", "1").is_err(), "no visible shadow beside it");
    let visible = StyleEdit { shadow_visible: Some(true), ..StyleEdit::default() };
    assert_eq!(ops_for("ShapeShdwType", Some(&val("1")), &visible), Ok(Vec::new()), "the visible shadow says it");
    assert!(ops_for("ShapeShdwType", Some(&val("2")), &visible).is_err(), "another type is carried");
    assert!(ops_for("ShapeShdwType", None, &visible).is_err(), "a type that is gone is carried as gone");
}

#[test]
fn a_cell_with_a_formula_is_refused_and_a_transparency_beyond_its_range_too() {
    let with_formula = Cell::read(Some("THEMEVAL()"), Some("#336699"), None, None, &mut 100);
    assert!(CellVal::of(&with_formula).is_err());
    let plain = Cell::constant(Value::from_text("0.5"));
    assert_eq!(CellVal::of(&plain).map(|v| v.number), Ok(Some(0.5)));
    assert!(ops_for("FillForegndTrans", Some(&val("1.5")), &StyleEdit::default()).is_err());
    assert!(ops_for("FillForegndTrans", Some(&val("x")), &StyleEdit::default()).is_err());
}
