//! Every vector of the batch, as data. A row is `(vector id, formula, expected value)`.
//!
//! `TEXTHEIGHT` and `TEXTWIDTH` measure with the text crate: their vectors are in `text_measure.rs`, and the ones about a cell that is
//! not `TheText` are here.

use std::sync::Arc;

use diacraft_calc::CellError::Value as Bad;
use diacraft_calc::{EvalCtx, Evaluator};
use diacraft_doc::{RowKey, TextPart};
use diacraft_testkit::build::ShapeBuilder;

use crate::{E, check_table, check_table_on, eval, eval_on, mismatch, probe};

const TABLE: &str = include_str!("text.tsv");

/// The date of the spec's 7 March 2031 at 16:05:09.
const AT: &str = "(DATE(2031,3,7)+TIME(16,5,9))";

fn fmt(value: &str, picture: &str) -> String {
    format!("FORMAT({value},\"{picture}\")")
}

/// A table of `FORMAT` rows: `(id, value, picture, expected text)`.
fn check_formats(rows: &[(&str, &str, &str, &str)]) {
    let mut failures = Vec::new();
    for (id, value, picture, want) in rows {
        let f = fmt(value, picture);
        let v = eval(&f);
        match &v {
            diacraft_calc::Value::Text(t) if &**t == *want => {}
            other => failures.push(format!("{id}: `{f}`: got {other:?}, expected {want:?}")),
        }
    }
    assert!(failures.is_empty(), "{} of {} vectors failed:\n{}", failures.len(), rows.len(), failures.join("\n"));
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
                "b" => E::B(r.bool("text")),
                "t" => E::T(leak(r.get("text"))),
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                other => panic!("text.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

#[test]
fn all_vectors() {
    check_table(&vectors("all_vectors"));
}

#[test]
fn all_the_locale_of_marks() {
    let with_language = |language: &str, formula: &str| {
        let (mut doc, at) = probe(|s| s, formula);
        Arc::make_mut(&mut doc.props).language = Some(Arc::from(language));
        let mut ctx = EvalCtx::default();
        Evaluator::new(&doc, &mut ctx).evaluate(&at)
    };
    assert_eq!(with_language("en-US", "FORMAT(1.5,\"0.00\")"), diacraft_calc::Value::text("1.50"));
    assert_eq!(with_language("de-DE", "FORMAT(1.5,\"0.00\")"), diacraft_calc::Value::text("1,50"));
    assert_eq!(with_language("de-DE", "DECIMALSEP()"), diacraft_calc::Value::text(","));
    assert_eq!(with_language("en-US", "DECIMALSEP()"), diacraft_calc::Value::text("."));
    // The grouping mark follows the decimal mark's locale.
    assert_eq!(with_language("de-DE", "FORMAT(1234.5,\"#,##0.0\")"), diacraft_calc::Value::text("1.234,5"));
    check_table(&[("ALL", r#"FORMATEX(1.5,"0.00",,,1031,0)"#, E::T("1,50")), ("DECIMALSEP", "DECIMALSEP()", E::T("."))]);
}

#[test]
fn a_number_joined_to_text_has_the_decimal_mark_of_the_drawing_s_language() {
    // The string form has the drawing's decimal mark, without a grouping mark; the unit and date marks stay.
    let with_language = |language: Option<&str>, formula: &str| {
        let (mut doc, at) = probe(|s| s, formula);
        Arc::make_mut(&mut doc.props).language = language.map(Arc::from);
        let mut ctx = EvalCtx::default();
        Evaluator::new(&doc, &mut ctx).evaluate(&at)
    };
    assert_eq!(with_language(Some("de-DE"), r#""x"&2.5"#), diacraft_calc::Value::text("x2,5"));
    assert_eq!(with_language(Some("fr-FR"), r#""x"&2.5"#), diacraft_calc::Value::text("x2,5"));
    assert_eq!(with_language(Some("en-US"), r#""x"&2.5"#), diacraft_calc::Value::text("x2.5"));
    assert_eq!(with_language(None, r#""x"&2.5"#), diacraft_calc::Value::text("x2.5"));
    assert_eq!(with_language(Some("de-DE"), r#""x"&25 mm"#), diacraft_calc::Value::text("x25MM"));
    assert_eq!(with_language(Some("de-DE"), r#""x"&2.5 mm"#), diacraft_calc::Value::text("x2,5MM"));
    assert_eq!(with_language(Some("de-DE"), r#"FORMAT(2.5,"@")"#), diacraft_calc::Value::text("2,5"));
    assert_eq!(with_language(Some("fr-FR"), r#"FORMAT(2.5,"@")"#), diacraft_calc::Value::text("2,5"));
    assert_eq!(with_language(Some("en-US"), r#"FORMAT(2.5,"@")"#), diacraft_calc::Value::text("2.5"));
}

#[test]
fn a_language_gives_the_same_marks_by_its_tag_and_by_its_number() {
    // Norwegian Nynorsk, 2068: `FORMATEX` reads the number, and `FORMAT` the tag of the drawing's language.
    check_table(&[("ALL", r#"FORMATEX(1.5,"0.00",,,2068)"#, E::T("1,50"))]);
    let (mut doc, at) = probe(|s| s, r#"FORMAT(1.5,"0.00")"#);
    Arc::make_mut(&mut doc.props).language = Some(Arc::from("nn-NO"));
    let mut ctx = EvalCtx::default();
    assert_eq!(Evaluator::new(&doc, &mut ctx).evaluate(&at), diacraft_calc::Value::text("1,50"));
}

#[test]
fn serbian_and_bosnian_have_the_marks_of_their_numbers_by_their_tags() {
    // 9242 is Serbian in Latin letters and 5146 Bosnian, as Croatian's primary language.
    for (tag, lcid) in [("sr-Latn-RS", 9242), ("bs-BA", 5146), ("hr-HR", 1050)] {
        let formula = format!(r##"FORMAT(1234.5,"#,##0.0")&FORMATEX(1234.5,"#,##0.0",,,{lcid})"##);
        let (mut doc, at) = probe(|s| s, &formula);
        Arc::make_mut(&mut doc.props).language = Some(Arc::from(tag));
        let mut ctx = EvalCtx::default();
        assert_eq!(Evaluator::new(&doc, &mut ctx).evaluate(&at), diacraft_calc::Value::text("1.234,51.234,5"), "{tag}");
    }
}

#[test]
fn picture_basics() {
    check_table(&vectors("picture_basics"));
}

#[test]
fn digits_before_the_point_print_when_the_picture_has_no_place_for_them() {
    // More digits before the point than placeholders all print. A picture that starts at the point has none.
    check_formats(&[
        ("PIC", "3.5", ".00", "3.50"),
        ("PIC", "-1234.5", ".0", "-1234.5"),
        ("PIC", "3.5", ".##", "3.5"),
        // A value below one still prints no zero.
        ("PIC", "0.5", ".00", ".50"),
    ]);
}

#[test]
fn a_date_under_a_numeric_picture_is_the_general_date() {
    check_formats(&[("PIC", AT, "esc(0)", "3/7/2031 4:05:09 PM")]);
}

#[test]
fn scientific_pictures() {
    check_table(&vectors("scientific_pictures"));
}

#[test]
fn rounding_is_half_away_from_zero_on_the_decimal_form() {
    check_table(&vectors("rounding_is_half_away_from_zero_on_the_decimal_form"));
}

#[test]
fn a_fixed_picture_rounds_the_value_as_v_prints_it() {
    // The tie is judged on the 16-digit form, the one `V` prints. In that form the first value is below the tie and the second is on it.
    check_formats(&[("PIC", "0.2849999999999999", "0.00", "0.28"), ("PIC", "0.285", "0.00", "0.29")]);
}

#[test]
fn a_value_that_rounds_to_zero_prints_scientific() {
    check_table(&vectors("a_value_that_rounds_to_zero_prints_scientific"));
}

#[test]
fn fractions() {
    check_table(&vectors("fractions"));
}

#[test]
fn a_fraction_picture_prints_the_whole_part_of_a_large_number() {
    // A value that is a whole number prints that number, as a picture of digits does.
    check_formats(&[("PIC", "1E20", "0", "100000000000000000000"), ("PIC", "1E20", "# #/#", "100000000000000000000")]);
}

#[test]
fn a_fraction_picture_with_no_whole_part_prints_a_large_number_in_its_parts() {
    check_formats(&[
        ("PIC", "-1E20", "# #/#", "-100000000000000000000"),
        ("PIC", "1E20", "#/#", "100000000000000000000/1"),
        ("PIC", "1E20", "#/4", "400000000000000000000/4"),
        ("PIC", "1E20", "#/#16", "100000000000000000000/1"),
    ]);
}

#[test]
fn unit_labels() {
    check_table(&vectors("unit_labels"));
}

#[test]
fn text_pictures() {
    check_table(&vectors("text_pictures"));
}

#[test]
fn date_pictures() {
    check_table(&vectors("date_pictures"));
}

#[test]
fn casts() {
    check_table(&vectors("casts"));
}

#[test]
fn feet_and_inches_as_text_carry_inches_that_round_to_a_foot() {
    // A value with long binary noise prints as a whole number, and twelve inches are a foot.
    check_table(&[("CAT", "1 FT 11.999999999999996 IN&\"\"", E::T("2' 0\"")), ("CAT", "5 FT 3 IN&\"\"", E::T("5' 3\""))]);
}

#[test]
fn a_date_joined_to_a_text_is_the_short_date_and_the_time_of_the_drawing_s_language() {
    // The machine's short date, a space and the time, for en-US and for a file that names no language.
    let whole_day = "3/7/2031 12:00:00 AM";
    let due = "Due 3/7/2031 12:00:00 AM";
    let serial = diacraft_calc::iso_to_serial("2031-03-07T16:05:09").unwrap();
    for language in [None, Some("en-US")] {
        let value = |formula: &str| {
            let (mut doc, at) = probe(|s| s, formula);
            Arc::make_mut(&mut doc.props).language = language.map(Arc::from);
            let mut ctx = EvalCtx::default();
            Evaluator::new(&doc, &mut ctx).evaluate(&at)
        };
        assert_eq!(value(r#"DATETIME("3/7/2031 16:05:09")&"""#), diacraft_calc::Value::text("3/7/2031 4:05:09 PM"), "{language:?}");
        assert_eq!(value(r#""Due "&DATE(2031,3,7)"#), diacraft_calc::Value::text(due), "{language:?}");
        assert_eq!(value(r#"FORMAT(DATE(2031,3,7),"@")"#), diacraft_calc::Value::text(whole_day), "{language:?}");
        assert_eq!(mismatch(&value(r#"DATETIME(DATETIME("3/7/2031 16:05:09")&"")"#), &E::Date(serial)), None, "{language:?}");
    }
}

#[test]
fn field_pictures() {
    check_table(&vectors("field_pictures"));
}

#[test]
fn characters() {
    check_table(&vectors("characters"));
}

#[test]
fn find_left_right_mid() {
    check_table(&vectors("find_left_right_mid"));
}

#[test]
fn lengths_count_utf16_units() {
    // The project rule: a character above U+FFFF is two units; a cut between its halves is U+FFFD and never a crash.
    check_table(&vectors("lengths_count_utf16_units"));
}

#[test]
fn lists() {
    check_table(&vectors("lists"));
}

#[test]
fn case_and_equality() {
    check_table(&vectors("case_and_equality"));
}

#[test]
fn editing_strings() {
    check_table(&vectors("editing_strings"));
}

#[test]
fn a_formula_built_with_listsep_parses() {
    let v = eval(r#""MAX(1"&LISTSEP()&"2)""#);
    let diacraft_calc::Value::Text(t) = v else { panic!("{v:?}") };
    assert!(diacraft_formula::parse(&t).ast.is_ok(), "{t}");
}

#[test]
fn a_huge_repeat_is_capped_and_never_exhausts_memory() {
    // The result is capped; project rule `#VALUE!` beyond the cap.
    check_table(&[("REPT", r#"REPT("abcdefghij",100000000)"#, E::Err(Bad)), ("REPT", r#"LEN(REPT("a",1000))"#, E::N(1000.0))]);
}

#[test]
fn shape_text() {
    let on = |text: &'static str| move |s: ShapeBuilder| s.text(text);
    check_table_on(on("Oak\n"), &[("SHAPETEXT", "SHAPETEXT(TheText)", E::T("Oak"))]);
    check_table_on(on("\n"), &[("SHAPETEXT", "SHAPETEXT(TheText)", E::T("")), ("SHAPETEXT", r#"SHAPETEXT(TheText)="""#, E::B(true))]);
    check_table_on(
        on("Ash\nElm\n"),
        &[("SHAPETEXT", "SHAPETEXT(TheText)", E::T("Ash\r\nElm")), ("SHAPETEXT", "SHAPETEXT(TheText,16)", E::T("Ash Elm"))],
    );
    check_table_on(on("a\tb"), &[("SHAPETEXT", "SHAPETEXT(TheText,4)", E::T("a b"))]);
    check_table_on(on("a  \tb"), &[("SHAPETEXT", "SHAPETEXT(TheText,64)", E::T("a b"))]);
    // Text with no final feed keeps what it has.
    check_table_on(on("Oak"), &[("SHAPETEXT", "SHAPETEXT(TheText)", E::T("Oak"))]);
    // A cell other than `TheText` gives empty text.
    check_table_on(on("Oak"), &[("SHAPETEXT", "SHAPETEXT(Width)", E::T(""))]);
}

#[test]
fn a_field_in_the_text_is_unsupported_unless_fields_are_left_out() {
    // Asks for a field's own row through its own picture (`FIG`). That expansion is not worked: the
    // call is unsupported and the saved value stands. With flag 2 the fields are left out, and the rest
    // is the text (`ab`).
    let with_field = |s: ShapeBuilder| {
        s.text_parts(vec![TextPart::Chars(Arc::from("a")), TextPart::Fld { ix: 0, text: Arc::from("Kite") }, TextPart::Chars(Arc::from("b\n"))])
            .row_cell("Field", None, RowKey::Ix(0), "Value", "Fig")
            .row_cell("Field", None, RowKey::Ix(0), "Format", "@+")
    };
    let v = eval_on(with_field, "SHAPETEXT(TheText)");
    assert!(matches!(&v, diacraft_calc::Value::Unsupported(n) if &**n == "SHAPETEXT"), "{v:?}");
    check_table_on(with_field, &[("SHAPETEXT", "SHAPETEXT(TheText,2)", E::T("ab"))]);
    let v = eval_on(with_field, "EVALTEXT(TheText)");
    assert!(matches!(&v, diacraft_calc::Value::Unsupported(n) if &**n == "EVALTEXT"), "{v:?}");
    // The same for a call inside another function: the unknown is not turned into a value.
    let v = eval_on(with_field, "LEN(SHAPETEXT(TheText))");
    assert!(matches!(v, diacraft_calc::Value::Unsupported(_)), "{v:?}");
}

#[test]
fn a_format_over_a_length_in_the_default_unit_is_unsupported() {
    // A width with no `U` prints in the document's unit, which this crate does not look up.
    let v = eval_on(|s| s.cell("Width", "2"), r#"FORMAT(Width,"0.00 u")"#);
    assert!(matches!(&v, diacraft_calc::Value::Unsupported(n) if &**n == "FORMAT"), "{v:?}");
    // A cast names the unit, so it is worked.
    let v = eval_on(|s| s.cell("Width", "2"), r#"FORMATEX(Width,"0.00 u",,"in")"#);
    assert_eq!(mismatch(&v, &E::T("2.00 in.")), None, "{v:?}");
    // A bare number, a number with a unit written, and a date are worked as before.
    check_table(&[("FORMAT", r#"FORMAT(2,"0.00")"#, E::T("2.00")), ("FORMAT", r#"FORMAT(2 in,"0.00 u")"#, E::T("2.00 in."))]);
}

#[test]
fn text_measures() {
    check_table(&[("TEXTHEIGHT", "TEXTHEIGHT(Width,4 in)", E::Err(Bad)), ("TEXTWIDTH", "TEXTWIDTH(Height)", E::Err(Bad))]);
    // A measure of real text is a number, in the faces the evaluator is given or the bundled ones (`text_measure.rs` holds the numbers).
    let v = eval_on(|s| s.text("Oak"), "TEXTWIDTH(TheText)");
    assert!(matches!(v, diacraft_calc::Value::Number(_)), "{v:?}");
}
