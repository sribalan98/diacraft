//! Every vector of the batch, as data.

use diacraft_calc::CellError;
use diacraft_doc::RowKey;
use diacraft_testkit::build::ShapeBuilder;

use crate::{E, check_table, check_table_on, eval_on, mismatch};

const TABLE: &str = include_str!("logic.tsv");

/// `Scratch.A1` holds 2 and its formula now fails with `#DIV/0!`; `Scratch.B1` holds `Scratch.A1*5` and 10.
fn failing_cell(s: ShapeBuilder) -> ShapeBuilder {
    s.row_formula("Scratch", None, RowKey::Ix(0), "A", "1/0", "2").row_formula("Scratch", None, RowKey::Ix(0), "B", "Scratch.A1*5", "10")
}

fn with_height_and_pin(height: &str, pin: &str) -> impl Fn(ShapeBuilder) -> ShapeBuilder {
    let (height, pin) = (height.to_owned(), pin.to_owned());
    move |s| s.cell("Height", &height).cell("PinX", &pin)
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
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                other => panic!("logic.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

fn flags(case: &str) -> Vec<(&'static str, bool, bool, bool, bool)> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| (leak(r.get("formula")), r.bool("iserror"), r.bool("iserr"), r.bool("iserrna"), r.bool("iserrvalue")))
        .collect()
}

#[test]
fn all_vectors() {
    check_table(&vectors("all_vectors"));
}

#[test]
fn all_a_string_naming_a_cell_is_read_as_a_formula() {
    let v = eval_on(|s| s.cell("Width", "3"), "NOT(\"Width\")");
    assert_eq!(mismatch(&v, &E::B(false)), None, "{v:?}");
}

#[test]
fn all_the_tests_see_the_error_of_a_bare_reference_and_arithmetic_does_not() {
    check_table_on(failing_cell, &vectors("failing_reference_rows"));
}

#[test]
fn a_dependson_of_a_cell_that_is_not_there_gives_the_lost_reference() {
    check_table_on(failing_cell, &vectors("missing_cell_rows"));
}

#[test]
fn all_the_na_spelling_is_the_one_ms_vsdx_requires() {
    assert_eq!(CellError::Na.text(), "#N/A");
    assert_eq!(CellError::from_text("#N/A!"), Some(CellError::Na));
    assert_eq!(CellError::from_text("#NA!"), Some(CellError::Na));
    assert_eq!(CellError::from_text("#DIV/0"), Some(CellError::DivZero));
    assert_eq!(CellError::from_text("#NUM"), Some(CellError::Num));
    assert_eq!(CellError::from_text("nonsense"), None);
}

#[test]
fn and_or_not() {
    check_table_on(
        with_height_and_pin("2", "0.5"),
        &[("AND", "AND(Height > 1, PinX > 1)", E::B(false)), ("OR", "OR(Height > 1,PinX > 1)", E::B(true))],
    );
    check_table_on(with_height_and_pin("2", "3"), &[("AND", "AND(Height > 1, PinX > 1)", E::B(true))]);
    check_table_on(with_height_and_pin("0.5", "0.5"), &[("OR", "OR(Height > 1,PinX > 1)", E::B(false))]);
    check_table(&vectors("and_or_not"));
    check_table_on(|s| s.cell_u("Height", "2", "IN"), &[("NOT", "NOT(Height > 0.75 in)", E::B(false))]);
    check_table_on(|s| s.cell_u("Height", "0.75", "IN"), &[("NOT", "NOT(Height > 0.75 in)", E::B(true))]);
}

#[test]
fn if_vectors() {
    check_table_on(|s| s.cell_u("Height", "2", "IN"), &[("IF", "IF(Height > 1.25 in,5,7)", E::N(5.0))]);
    check_table_on(|s| s.cell_u("Height", "1.25", "IN"), &[("IF", "IF(Height > 1.25 in,5,7)", E::N(7.0))]);
    check_table(&vectors("if_vectors"));
}

#[test]
fn if_setf_writes_nothing_while_a_cell_is_evaluated() {
    // The branch's value is 0 and `Scratch.A1` stays what it was, whether or not the branch is taken: the evaluator holds the document and never changes
    // it. The commit that worked the cell out makes the write the call asked for (`setf_effects.rs`).
    for (a1, expected) in [("3", 3.0), ("7", 7.0)] {
        let formula = "IF(Scratch.A1>5,SETF(GetRef(Scratch.A1),5),0)";
        let setup = |s: ShapeBuilder| s.row_cell("Scratch", None, RowKey::Ix(0), "A", a1);
        let v = eval_on(setup, formula);
        assert_eq!(mismatch(&v, &E::N(0.0)), None, "A1 = {a1}: {v:?}");
        // The cell is read again after: nothing wrote to it.
        let v = eval_on(setup, "Scratch.A1");
        assert_eq!(mismatch(&v, &E::N(expected)), None, "A1 = {a1}: {v:?}");
    }
}

#[test]
fn iferror_vectors() {
    check_table(&vectors("iferror_vectors"));
}

#[test]
fn the_error_tests() {
    check_table(&vectors("the_error_tests"));
}

#[test]
fn iserror_table_over_every_class() {
    // The table, row by row: (error as a formula, ISERROR, ISERR, ISERRNA, ISERRVALUE).
    let rows = flags("iserror_classes");
    for (f, iserror, iserr, iserrna, iserrvalue) in rows {
        for (name, expected) in [("ISERROR", iserror), ("ISERR", iserr), ("ISERRNA", iserrna), ("ISERRVALUE", iserrvalue)] {
            let v = crate::eval(&format!("{name}({f})"));
            assert_eq!(mismatch(&v, &E::B(expected)), None, "{name}({f})");
        }
    }
}

#[test]
fn iserrvalue_with_a_cell_given_a_word_and_na_ref() {
    check_table(&vectors("iserrvalue_with_a_cell_given_a_word_and_na_ref"));
}

#[test]
fn a_reference_to_a_row_that_is_not_there_is_ref() {
    // And cells-sheets: project rule `#REF!`, and a test of it says so.
    check_table(&vectors("a_reference_to_a_row_that_is_not_there_is_ref"));
}

#[test]
fn a_failing_cell_with_no_saved_value_carries_its_error() {
    // A cell with `E` `#N/A` and no `V`.
    let setup = |s: ShapeBuilder| {
        use diacraft_doc::{Cell, CellAddr};
        let mut cell = Cell::new();
        cell.error = Some("#N/A".into());
        s.set(CellAddr::in_row("Scratch", None, RowKey::Ix(0), "A"), cell)
    };
    let v = eval_on(setup, "ISERRNA(Scratch.A1)");
    assert_eq!(mismatch(&v, &E::B(true)), None, "{v:?}");
}

#[test]
fn a_boolean_result_is_a_boolean_for_the_file() {
    // `V` 1 and `U` `BOOL`, not a plain number with no `U`.
    let v = crate::eval("AND(3>2,4>2)");
    let encoded = diacraft_calc::encode(&v).unwrap();
    assert_eq!((encoded.v.as_str(), encoded.u.as_deref()), ("1", Some("BOOL")));
}

#[test]
fn a_string_that_is_not_a_formula_reads_false() {
    // A string that cannot be read is FALSE, one that does not even parse included.
    check_table(&vectors("a_string_that_is_not_a_formula_reads_false"));
}
