//! Every vector of the batch that the evaluator works, as data.
//!
//! **Run in `theme.rs`, not here:** `THEMEVAL` under an explicit theme (the THEMEVAL vectors 1, 3 and 5 to 13), `THEMECBV` and
//! `THEMEPROP`, which read a theme part's lists. What stays `Unsupported` under an explicit theme is a file with no theme
//! part, a custom colour scheme and the properties not worked out (a test below pins the first): the saved value then stands, and the oracle
//! counts the cell under `unsupported` and never as agreed.

use diacraft_calc::CellError::Value;
use diacraft_calc::{EvalCtx, Evaluator};
use diacraft_doc::{ColorEntry, RowKey};
use diacraft_testkit::build::ShapeBuilder;

use crate::{E, check_table, check_table_on, eval, eval_on, mismatch, probe};

const TABLE: &str = include_str!("colour.tsv");

/// A colour as the spec prints it.
#[expect(clippy::cast_possible_truncation, reason = "the test's colour is six hex digits")]
fn c(hex: &str) -> E {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
    E::Col((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

fn vectors(case: &str) -> Vec<(&'static str, &'static str, E)> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| {
            let formula = leak(r.get("formula"));
            let expected = match r.get("result") {
                "n" => E::N(r.f64("number")),
                "u" => E::U(r.f64("number"), diacraft_units::parse_unit(r.get("unit")).unwrap()),
                "b" => E::B(r.bool("text")),
                "t" => E::T(leak(r.get("text"))),
                "col" => c(r.get("text")),
                "any" => E::Any(r.f64("number")),
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                "unsupported" => E::Unsupported,
                other => panic!("colour.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

#[test]
fn rgb_and_the_conversions() {
    check_table(&vectors("rgb_and_the_conversions"));
}

#[test]
fn the_parts_of_a_colour() {
    check_table(&vectors("the_parts_of_a_colour"));
}

#[test]
fn a_part_of_a_colour_cell_goes_through_the_rgb_it_holds() {
    // A cell holding `HSL(10,20,30)` has `V` `#231f1d`, so the hue of that cell is 13 and not 10.
    let setup = |s: ShapeBuilder| s.row_formula("User", None, RowKey::name("Q"), "Value", "HSL(10,20,30)", "#231f1d");
    check_table_on(setup, &[("HUE", "HUE(User.Q)", E::N(13.0)), ("HUE", "HUE(HSL(10,20,30))", E::N(10.0))]);
    // The colour `HSL(10,20,30)` is, the one the spec saved.
    let v = eval("HSL(10,20,30)");
    assert_eq!(mismatch(&v, &c("#231f1d")), None, "{v:?}");
}

#[test]
fn a_colour_table_entry_and_a_missing_index() {
    // An index beyond the palette names a `ColorEntry` by `IX`, and one in neither is colour 0.
    for (formula, expected) in [("GREEN(300)", 0.0), ("BLUE(30)", 86.0)] {
        let (mut doc, at) = probe(|s| s, formula);
        doc.colors = std::sync::Arc::new(vec![ColorEntry { ix: 30, rgb: "#123456".into() }]);
        let mut ctx = EvalCtx::default();
        let v = Evaluator::new(&doc, &mut ctx).evaluate(&at);
        assert_eq!(mismatch(&v, &E::N(expected)), None, "{formula}: {v:?}");
    }
}

/// And: a truth value is the fixed palette's white or black, never an entry of the drawing's colour
/// table, and a comparison with a colour cell compares the number of that colour in the table.
#[test]
fn lum_of_a_truth_value_and_of_a_comparison_with_a_colour_cell() {
    let cases = [
        ("LUM", 1, "#336699", "LUM(TRUE)", 240.0),
        ("LUM", 1, "#336699", "LUM(FALSE)", 0.0),
        ("LUM", 1, "#336699", "LUM(2>1)", 240.0),
        ("LUM", 1, "#336699", "LUM(1>2)", 0.0),
        ("LUM", 30, "#f3e9dc", "IF(LUM(FillForegnd<200),5,6)", 5.0),
        ("LUM", 30, "#f3e9dc", "IF(LUM(FillForegnd>10),5,6)", 5.0),
    ];
    for (id, ix, rgb, formula, expected) in cases {
        let (mut doc, at) = probe(|s| s.cell("FillForegnd", "#f3e9dc"), formula);
        doc.colors = std::sync::Arc::new(vec![ColorEntry { ix, rgb: rgb.into() }]);
        let mut ctx = EvalCtx::default();
        let v = Evaluator::new(&doc, &mut ctx).evaluate(&at);
        assert_eq!(mismatch(&v, &E::N(expected)), None, "{id} {formula}: {v:?}");
    }
}

/// The project rule: a colour compared with a number reads as its index in the drawing's colour table, on either side and for each of the six comparisons. The fixed palette counts, a colour
/// the table does not hold reads as 0, and a colour that is not compared stays no number.
#[test]
fn a_colour_compared_with_a_number_reads_as_its_index_in_the_colour_table() {
    let cases = [
        ("#f3e9dc", "IF(10<FillForegnd,5,6)", E::N(5.0)),
        ("#f3e9dc", "IF(30=FillForegnd,5,6)", E::N(5.0)),
        ("#f3e9dc", "IF(FillForegnd=30,5,6)", E::N(5.0)),
        ("#f3e9dc", "IF(FillForegnd<>30,5,6)", E::N(6.0)),
        ("#f3e9dc", "IF(FillForegnd<=30,5,6)", E::N(5.0)),
        ("#f3e9dc", "IF(31<=FillForegnd,5,6)", E::N(6.0)),
        ("#f3e9dc", "IF(FillForegnd>=31,5,6)", E::N(6.0)),
        ("#ffffff", "IF(FillForegnd=1,5,6)", E::N(5.0)),
        ("#123456", "IF(FillForegnd=0,5,6)", E::N(5.0)),
        ("#f3e9dc", "FillForegnd-0", E::Err(Value)),
    ];
    for (colour, formula, expected) in cases {
        let (mut doc, at) = probe(|s| s.cell("FillForegnd", colour), formula);
        doc.colors = std::sync::Arc::new(vec![ColorEntry { ix: 30, rgb: "#f3e9dc".into() }]);
        let mut ctx = EvalCtx::default();
        let v = Evaluator::new(&doc, &mut ctx).evaluate(&at);
        assert_eq!(mismatch(&v, &expected), None, "{colour} {formula}: {v:?}");
    }
}

/// Two colours compared with `=` compare their bytes, and `<>` is its negation. Ordering two colours is left unreached.
#[test]
fn two_colours_are_equal_where_their_bytes_are() {
    let cases = [
        ("IF(FillForegnd=RGB(243,233,220),5,6)", E::N(5.0)),
        ("IF(FillForegnd=RGB(243,233,221),5,6)", E::N(6.0)),
        ("IF(FillForegnd<>RGB(243,233,220),5,6)", E::N(6.0)),
        ("IF(RGB(0,0,0)<>FillForegnd,5,6)", E::N(5.0)),
        ("FillForegnd<RGB(0,0,0)", E::Err(Value)),
        ("FillForegnd>=RGB(0,0,0)", E::Err(Value)),
    ];
    for (formula, expected) in cases {
        let (doc, at) = probe(|s| s.cell("FillForegnd", "#f3e9dc"), formula);
        let mut ctx = EvalCtx::default();
        let v = Evaluator::new(&doc, &mut ctx).evaluate(&at);
        assert_eq!(mismatch(&v, &expected), None, "{formula}: {v:?}");
    }
}

/// A colour compared with a number is looked for through the drawing's colour table, and the evaluation is charged for reading it: a full table costs hundreds of steps each time.
#[test]
fn a_colour_compared_with_a_number_is_charged_for_the_table_it_is_looked_for_in() {
    let (mut doc, at) = probe(|s| s.cell("FillForegnd", "#f3e9dc"), "IF(FillForegnd>0,5,6)");
    let entries = (24_u32..).take(diacraft_doc::MAX_COLOR_ENTRIES).map(|ix| ColorEntry { ix, rgb: "#123456".into() }).collect();
    doc.colors = std::sync::Arc::new(entries);
    let mut ctx = EvalCtx::default();
    let v = Evaluator::new(&doc, &mut ctx).evaluate(&at);
    assert_eq!(mismatch(&v, &E::N(6.0)), None, "a colour the table does not hold reads as 0: {v:?}");
    assert!(ctx.stats.steps >= diacraft_doc::MAX_COLOR_ENTRIES as u64 / 8, "the table was charged: {:?}", ctx.stats);
}

#[test]
fn tint_shade_tone_and_blend() {
    check_table(&vectors("tint_shade_tone_and_blend"));
}

#[test]
fn theme_wrappers() {
    check_table(&vectors("theme_wrappers"));
}

#[test]
fn isthemed_follows_the_colour_scheme_cell() {
    check_table_on(|s| s.cell("ColorSchemeIndex", "33"), &[("ISTHEMED", "ISTHEMED()", E::B(true))]);
    check_table_on(|s| s.cell("ColorSchemeIndex", "0"), &[("ISTHEMED", "ISTHEMED()", E::B(false))]);
    check_table_on(|s| s.cell("ColorSchemeIndex", "33").cell("EffectSchemeIndex", "0"), &[("ISTHEMED", "ISTHEMED()", E::B(true))]);
    // 65534 reads the page, and a page holding none is no theme.
    check_table_on(|s| s.cell("ColorSchemeIndex", "65534"), &[("ISTHEMED", "ISTHEMED()", E::B(false))]);
}

#[test]
fn the_fixed_theme() {
    let setup = |s: ShapeBuilder| s.row_cell("User", None, RowKey::name("msvThemeColors"), "Value", "5");
    check_table_on(setup, &[("THEME", "THEME(\"FillColor\")", c("#6fbbce"))]);
    check_table(&[("THEME", "THEME(\"FillColor\")", c("#96afcf")), ("THEME", "THEME(\"NoSuchProperty\")", E::Err(Value))]);
    let setup = |s: ShapeBuilder| s.row_cell("User", None, RowKey::name("msvThemeEffects"), "Value", "3");
    check_table_on(setup, &[("THEME", "THEME(\"LineWeight\")", E::Any(0.016666667))]);
}

#[test]
fn theme_with_a_colour_as_its_argument_is_unsupported_and_with_a_text_that_is_no_property_it_is_an_error() {
    // The reference's Color by Value rows call THEME with an RGB colour, which no page documents; the saved value stands.
    let setup = |s: ShapeBuilder| s.row_cell("User", None, RowKey::name("msvThemeColors"), "Value", "5");
    check_table_on(setup, &[("THEME", "THEME(RGB(191,64,64))", E::Unsupported), ("THEME", "THEME(RGB(0,0,0))", E::Unsupported)]);
    check_table(&vectors("theme_with_a_colour_as_its_argument_is_unsupported_and_with_a_text_that_is_no_property_it_is_an_error"));
}

#[test]
fn themeval_with_no_theme() {
    // All five cells 0.
    let none = |s: ShapeBuilder| {
        s.cell("ThemeIndex", "0")
            .cell("ColorSchemeIndex", "0")
            .cell("EffectSchemeIndex", "0")
            .cell("ConnectorSchemeIndex", "0")
            .cell("FontSchemeIndex", "0")
    };
    check_table_on(none, &vectors("themeval_with_no_theme"));
    // 65534 and a page that holds no scheme cell is no theme either.
    let by_page = |s: ShapeBuilder| s.cell("ThemeIndex", "65534").cell("ColorSchemeIndex", "65534").cell("FontSchemeIndex", "65534");
    check_table_on(by_page, &[("THEMEVAL", "THEMEVAL(\"FillColor\")", c("#96afcf"))]);
    // No cell at all: the page holds none, which is 0.
    check_table(&[("THEMEVAL", "THEMEVAL(\"FillColor\")", c("#96afcf"))]);
}

#[test]
fn a_theme_with_no_part_to_answer_is_unsupported() {
    // With a theme selected the answer is in the theme part, and this document has none: no value, so the saved one stands (`theme.rs` has
    // the same call answered by a part).
    let themed = |s: ShapeBuilder| {
        s.cell("ThemeIndex", "40")
            .cell("ColorSchemeIndex", "40")
            .cell("EffectSchemeIndex", "40")
            .cell("ConnectorSchemeIndex", "40")
            .cell("FontSchemeIndex", "40")
    };
    let v = eval_on(themed, "THEMEVAL(\"AccentColor3\")");
    assert_eq!(mismatch(&v, &E::Unsupported), None, "{v:?}");
    // THEMECBV: the stop is checked first, and no theme leaves the colour as it is.
    let none = |s: ShapeBuilder| s.cell("ThemeIndex", "0").cell("ColorSchemeIndex", "0");
    check_table_on(none, &vectors("a_theme_with_no_part_to_answer_is_unsupported"));
}

#[test]
fn a_string_spelling_a_colour_is_read_into_a_colour_cell() {
    // `FillForegnd` holding a reference to a string cell that spells an `RGB` call is that colour.
    let setup = |s: ShapeBuilder| {
        let text = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("RGB(10,20,30)")).with_unit("STR");
        s.set(diacraft_doc::CellAddr::in_row("User", None, RowKey::name("Q"), "Value"), text).formula("FillForegnd", "GUARD(User.Q)", "#0A141E")
    };
    let (doc, _) = probe(setup, "1");
    let at = diacraft_calc::CellAddress::new(
        diacraft_doc::SheetRef::Shape(diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(1), 0)),
        diacraft_doc::CellAddr::direct("FillForegnd"),
    );
    let mut ctx = EvalCtx::default();
    let v = Evaluator::new(&doc, &mut ctx).evaluate(&at);
    assert_eq!(mismatch(&v, &c("#0a141e")), None, "{v:?}");
}

#[test]
fn colours_are_written_in_lower_case_without_a_palette_index() {
    let v = eval("RGB(255,0,0)");
    let encoded = diacraft_calc::encode(&v).unwrap();
    assert_eq!(encoded.v, "#ff0000");
    // Read back, a colour is a colour whatever the case.
    assert_eq!(diacraft_calc::decode("#FF0000", None, None), v);
    assert_eq!(diacraft_calc::decode("#ff0000", None, None), v);
}

#[test]
fn the_theme_tables_match_the_spec() {
    // Spot checks of the generated table against the spec's rows (the generator read the same table).
    let check = |scheme: u32, property: &str, want: &str| {
        let setup = move |s: ShapeBuilder| s.row_cell("User", None, RowKey::name("msvThemeColors"), "Value", &scheme.to_string());
        let v = eval_on(setup, &format!("THEME(\"{property}\")"));
        assert_eq!(mismatch(&v, &c(want)), None, "scheme {scheme} {property}: {v:?}");
    };
    check(0, "BackgroundColor", "#ffffff");
    check(0, "AccentColor5", "#f59d56");
    check(22, "BackgroundColor", "#eeece1");
    check(23, "TextColor", "#ffffff");
    check(56, "AccentColor5", "#05e0db");
    check(56, "FillColor", "#31b6fd");
    check(36, "LineColor", "#404040");
}
