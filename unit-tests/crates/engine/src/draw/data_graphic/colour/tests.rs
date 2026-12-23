use super::chain::{fill_formula, text_formula};
use super::*;

#[test]
fn the_theme_of_an_rgb_colour_is_read_and_shown_as_the_reference_showed_it() {
    assert_eq!(theme_of_rgb("Theme(RGB(191, 64, 64))"), Some((191, 64, 64)));
    assert_eq!(theme_of_rgb(" THEME(rgb(1,2,3)) "), Some((1, 2, 3)));
    for text in [
        "",
        "#ff0000",
        "Theme(RGB(1, 2))",
        "Theme(RGB(1, 2, 3, 4))",
        "Theme(RGB(256, 2, 3))",
        "Theme(RGB(a, 2, 3))",
        "Theme(RGB(1, 2, 3)",
        "Theme(1, 2, 3)",
    ] {
        assert_eq!(theme_of_rgb(text), None, "{text:?}");
    }
    assert_eq!(shown(191, 64, 64), Rgb(253, 0, 0));
    assert_eq!(shown(191, 159, 64), Rgb(253, 190, 0));
    // The first sixteen rows of the generator, as the owner checked them: each base, and the colour it shows (rows 4 and 6 give 63 where the reference read 64).
    let rows = [
        ((191, 64, 64), (253, 0, 0)),
        ((191, 159, 64), (253, 190, 0)),
        ((128, 191, 64), (126, 253, 0)),
        ((64, 191, 96), (0, 253, 63)),
        ((64, 191, 191), (0, 253, 253)),
        ((64, 96, 191), (0, 63, 253)),
        ((128, 64, 191), (126, 0, 253)),
        ((191, 64, 159), (253, 0, 190)),
        ((191, 112, 64), (253, 95, 0)),
        ((175, 191, 64), (221, 253, 0)),
        ((80, 191, 64), (32, 253, 0)),
        ((64, 191, 143), (0, 253, 158)),
        ((64, 143, 191), (0, 158, 253)),
        ((80, 64, 191), (32, 0, 253)),
        ((175, 64, 191), (221, 0, 253)),
        ((191, 64, 112), (253, 0, 95)),
    ];
    for (n, (base, want)) in rows.into_iter().enumerate() {
        assert_eq!(offered(n + 1), (Rgb(base.0, base.1, base.2), Rgb(want.0, want.1, want.2)), "row {}", n + 1);
        assert_eq!(shown(base.0, base.1, base.2), Rgb(want.0, want.1, want.2), "row {}", n + 1);
        assert_eq!(offered_fill(n + 1), format!("Theme(RGB({}, {}, {}))", base.0, base.1, base.2));
    }
    // The hue of every row is in 0 up to 360 and no two rows share one, up to the most rows a table holds.
    let hues: Vec<f64> = (1..=MAX_ASSIGNMENTS).map(offered_hue).collect();
    assert!(hues.iter().all(|h| (0.0..360.0).contains(h)));
    assert!(hues.iter().enumerate().all(|(i, a)| hues.iter().skip(i + 1).all(|b| a != b)));
    // A round fills the middle of the gaps: row 17 is 11.25 degrees and row 33 is 5.625.
    assert_eq!((offered_hue(9), offered_hue(17), offered_hue(33)), (22.5, 11.25, 5.625));
    assert_eq!(shown_fill("Theme(RGB(191, 64, 64))"), Some(Rgb(253, 0, 0)));
    assert_eq!(shown_fill("#fd0000"), None);
    // Any other base shows its hue at full saturation, the largest channel 253 and the smallest 0, whatever its lightness (B3); a grey shows as itself.
    assert_eq!(shown(64, 64, 191), Rgb(0, 0, 253));
    assert_eq!(shown(10, 10, 200), Rgb(0, 0, 253));
    assert_eq!(shown(255, 128, 0), Rgb(253, 127, 0));
    assert_eq!(shown(128, 128, 128), Rgb(128, 128, 128));
    // The base of row 17 (hue 11.25 degrees) is looked up, and shows what the generator says.
    let (base, wanted) = offered(17);
    assert_eq!(shown(base.0, base.1, base.2), wanted);
    assert_eq!((wanted.0, wanted.2), (253, 0));
}

#[test]
fn row_17_and_every_row_of_the_generator_hold_the_rule_of_the_shown_colour() {
    assert_eq!(offered(17), (Rgb(191, 88, 64), Rgb(253, 47, 0)));
    assert_eq!(offered_fill(17), "Theme(RGB(191, 88, 64))");
    for n in 1..=MAX_ASSIGNMENTS {
        let (base, shown_here) = offered(n);
        let (most, least) = (shown_here.0.max(shown_here.1).max(shown_here.2), shown_here.0.min(shown_here.1).min(shown_here.2));
        assert_eq!((most, least), (253, 0), "row {n}");
        assert_eq!(shown(base.0, base.1, base.2), shown_here, "row {n}");
    }
    // A base of no hue shows as itself.
    assert_eq!(shown_fill("Theme(RGB(128, 128, 128))"), Some(Rgb(128, 128, 128)));
}

#[test]
fn a_range_row_with_no_fill_is_the_themes_fill_mixed_with_white_by_its_place_and_a_unique_row_with_none_colours_nothing() {
    let formulas: Vec<String> = (0..5).map(open_range_formula).collect();
    assert_eq!(formulas[0], "BLEND(THEMEVAL(\"FillColor\"),RGB(255,255,255),0)");
    assert!(formulas[1].ends_with(",1/3)") && formulas[2].ends_with(",2/3)") && formulas[3].ends_with(",1)") && formulas[4].ends_with(",1)"));
    for formula in &formulas {
        assert!(diacraft_formula::parse(formula).ast.is_ok(), "{formula}");
    }
    let range = Assignment { matches: Matches::Range { from: "0".to_owned(), to: "5".to_owned() }, fill: String::new(), text_color: None };
    let unique = Assignment { matches: Matches::Value("x".to_owned()), fill: String::new(), text_color: None };
    assert_eq!(fill_formula(&range, 1), Some(formulas[1].clone()));
    assert_eq!(fill_formula(&unique, 1), None);
    assert_eq!(swatch_word(&range, 2), "open:2");
    assert_eq!(swatch_word(&unique, 2), "");
    let coloured = Assignment { fill: "#00ff00".to_owned(), text_color: Some("#112233".to_owned()), ..range };
    assert_eq!(fill_formula(&coloured, 0).as_deref(), Some("RGB(0,255,0)"));
    assert_eq!(text_formula(&coloured).as_deref(), Some("RGB(17,34,51)"));
    assert_eq!(text_formula(&Assignment { text_color: None, ..coloured }), None, "Use Default sets no text colour");
}

#[test]
fn the_formulas_of_the_assignments_are_one_if_for_each_in_table_order_and_the_old_fill_last() {
    let fields = [];
    let item = |field: &str, assignments: Vec<Assignment>| {
        let mut item = Item::new(ItemType::ColorByValue, field);
        item.assignments = assignments;
        item
    };
    let on = |value: &str, fill: &str| Assignment { matches: Matches::Value(value.to_owned()), fill: fill.to_owned(), text_color: None };
    // A field the shape lacks gives no chain.
    assert_eq!(fill_chain(&[item("{Status}", vec![on("On", "#00ff00")])], &fields, "RGB(1,2,3)"), None);
    // An expression's value is read from its row, as a number or a text.
    let chain = fill_chain(&[item("A+1", vec![on("On", "#00ff00"), on("5", "Theme(RGB(191, 64, 64))")])], &fields, "RGB(1,2,3)").expect("a chain");
    assert!(chain.more.is_empty(), "two rows stand in one formula");
    assert_eq!(
        chain.formula,
        "IF(STRSAME(User.DiaCraftDgValue1,\"On\"),RGB(0,255,0),IF(IF(NOT(ISERRVALUE(User.DiaCraftDgValue1+0)),User.DiaCraftDgValue1=5,STRSAME(User.DiaCraftDgValue1,\"5\")),RGB(253,0,0),RGB(1,2,3)))"
    );
    assert!(diacraft_formula::parse(&chain.formula).ast.is_ok());
}

#[test]
fn a_kept_cell_comes_back_as_it_was() {
    for (value, formula, want) in [
        ("F1||#ff0000", "RGB(255,0,0)", Some(Cell::with_formula("RGB(255,0,0)", Some(Value::from_text("#ff0000"))))),
        ("C1|BOOL|1", "", Some(Cell::constant(Value::from_text("1")).with_unit("BOOL"))),
        ("A0||", "", None),
        ("R0||", "", None),
        ("not a kept cell", "", None),
    ] {
        assert_eq!(decode(value, formula), want, "{value}");
    }
}

#[test]
fn the_name_of_a_kept_cell_names_it_back() {
    for addr in [CellAddr::direct("FillForegnd"), CellAddr::direct("HideText"), CellAddr::in_row("Character", None, RowKey::Ix(3), "Color")] {
        assert_eq!(kept_name(&addr).as_deref().and_then(kept_addr), Some(addr));
    }
}

#[test]
fn a_row_past_2_to_the_53_has_a_hue_below_360_and_shows_as_hue_0_did() {
    // Kani's counterexample, row 2^63: the place in its round rounded up to the round's end, and the hue was 360 exactly.
    for n in [1usize << 53, 1 << 63, usize::MAX] {
        let hue = offered_hue(n);
        assert!((0.0..360.0).contains(&hue), "row {n}: {hue}");
    }
    assert_eq!(offered_hue(1 << 53), 0.0);
    // A hue of 360 is shown as hue 0, so the colours of such a row are what they were.
    assert_eq!(
        (hue_channels(360.0, 127.5, 63.75), hue_channels(360.0, 253.0, 0.0)),
        (hue_channels(0.0, 127.5, 63.75), hue_channels(0.0, 253.0, 0.0))
    );
    // The rows a table has keep their hues: 1 to 8 step 45 degrees, row 256 is the last of its round.
    assert_eq!((offered_hue(1), offered_hue(8), offered_hue(256)), (0.0, 315.0, 358.593_75));
}
