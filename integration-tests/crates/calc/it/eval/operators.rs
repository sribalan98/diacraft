//! Every vector of the batch, as data. The currency and date rows are in `date_time.rs`, which has `CY` and `DATE`.

use diacraft_calc::CellError::{DivZero, Na, Value};
use diacraft_doc::RowKey;
use diacraft_units::Unit::DrawingDefault;

use crate::{E, check_table, eval, eval_on, mismatch};

const TABLE: &str = include_str!("operators.tsv");

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

fn vectors(case: &str, count: usize) -> Vec<(&'static str, &'static str, E)> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|r| r.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows.into_iter()
        .map(|r| {
            let formula = leak(r.get("formula"));
            let expected = match r.get("result") {
                "n" => E::N(r.f64("number")),
                "u" => E::U(r.f64("number"), diacraft_units::parse_unit(r.get("unit")).unwrap()),
                "d" => E::D(r.f64("number"), diacraft_units::parse_unit(r.get("unit")).unwrap(), i8::try_from(r.i64("dim")).unwrap()),
                "b" => E::B(r.bool("text")),
                "t" => E::T(leak(r.get("text"))),
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                "any" => E::Any(r.f64("number")),
                other => panic!("operators.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

#[test]
fn all_vectors() {
    check_table(&vectors("all_vectors", 33));
}

#[test]
fn all_a_cell_with_no_unit_acts_as_the_default_unit() {
    // A `Width` cell with `V` 3 and no `U` is 3 `DL`, so a product keeps `DL`.
    let v = eval_on(|s| s.cell("Width", "3"), "Width*0.4321");
    assert_eq!(mismatch(&v, &E::U(1.2963, DrawingDefault)), None, "{v:?}");
}

#[test]
fn all_a_string_naming_cells_is_read_as_the_formula_it_spells() {
    let v = eval_on(|s| s.cell("Width", "3"), "\"Width*2\"*5");
    assert_eq!(mismatch(&v, &E::Any(30.0)), None, "{v:?}");
}

#[test]
fn all_a_reference_to_a_failing_cell_reads_its_last_good_value() {
    // `Scratch.A1` holds 2 and its formula now fails; `Scratch.A1*5` is 10 with no error.
    let setup = |s: diacraft_testkit::build::ShapeBuilder| s.row_formula("Scratch", None, RowKey::Ix(0), "A", "1/0", "2");
    let v = eval_on(setup, "Scratch.A1*5");
    assert_eq!(mismatch(&v, &E::N(10.0)), None, "{v:?}");
    // The cell itself holds the error, with its value kept.
    let v = eval_on(setup, "Scratch.A1");
    assert_eq!(mismatch(&v, &E::N(2.0)), None, "a reference reads the last good value: {v:?}");
}

#[test]
fn add_vectors() {
    check_table(&vectors("add_vectors", 15));
}

#[test]
fn cat_vectors() {
    check_table(&vectors("cat_vectors", 9));
}

#[test]
fn div_vectors() {
    check_table(&vectors("div_vectors", 15));
}

#[test]
fn exact_family_vectors() {
    check_table(&vectors("exact_family_vectors", 19));
}

#[test]
fn tolerance_family_vectors() {
    check_table(&vectors("tolerance_family_vectors", 26));
}

/// The symbol comparisons of two infinities follow IEEE (a project rule: leaves infinity open): an infinity equals itself, is
/// neither above nor below itself, and differs from the other one. The gap `inf - inf` is NaN, and every test of it is false, `=` and `<>`
/// both, so a comparison by the gap alone would make `(1E308*10) = (1E308*10)` FALSE.
#[test]
fn two_infinities_compare_as_ieee() {
    let (inf, ninf) = ("(1E308*10)", "(-1E308*10)");
    let mut failures = Vec::new();
    for (a, b, rows) in [
        // Equal: `=`, `>=` and `<=` hold, `<>`, `>` and `<` do not.
        (inf, inf, [true, false, true, false, true, false]),
        (ninf, ninf, [true, false, true, false, true, false]),
        // Opposite infinities.
        (inf, ninf, [false, true, true, true, false, false]),
        (ninf, inf, [false, true, false, false, true, true]),
        // An infinity and a number far from it, either side, are as ever.
        (inf, "5", [false, true, true, true, false, false]),
        ("5", inf, [false, true, false, false, true, true]),
        (ninf, "5", [false, true, false, false, true, true]),
        ("5", ninf, [false, true, true, true, false, false]),
        // The largest finite number is not infinity.
        (inf, "1.7976931348623157E308", [false, true, true, true, false, false]),
    ] {
        for (op, want) in ["=", "<>", ">=", ">", "<=", "<"].into_iter().zip(rows) {
            let formula = format!("{a} {op} {b}");
            let v = eval(&formula);
            if mismatch(&v, &E::B(want)).is_some() {
                failures.push(format!("{formula}: {v:?}, wanted {want}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn mul_vectors() {
    check_table(&vectors("mul_vectors", 17));
}

#[test]
fn pct_vectors() {
    check_table(&vectors("pct_vectors", 8));
}

#[test]
fn sub_vectors() {
    check_table(&vectors("sub_vectors", 10));
}

#[test]
fn signs_vectors() {
    check_table(&vectors("signs_vectors", 18));
}

#[test]
fn an_operand_error_comes_back_whatever_the_operator() {
    // None of the 20 is an exception, and the leftmost error wins.
    for f in ["_ADD(NA(),1)", "_SUB(NA(),1)", "_MUL(NA(),1)", "_DIV(NA(),1)", "_CAT(NA(),1)", "_FEQ(NA(),1)", "_EEQ(NA(),1)", "_PCT(NA())"] {
        let v = eval(f);
        assert_eq!(mismatch(&v, &E::Err(Na)), None, "{f}");
    }
    let v = eval("(7/0)+NA()");
    assert_eq!(mismatch(&v, &E::Err(DivZero)), None, "the leftmost error wins");
}

#[test]
fn the_wrong_number_of_arguments_is_an_error_and_no_crash() {
    for f in ["_ADD(13)", "_ADD(13,)", "_ADD(1,2,3)", "_UMINUS()", "_PCT(1,2)", "_ADD()"] {
        let v = eval(f);
        assert_eq!(mismatch(&v, &E::Err(Value)), None, "{f}: {v:?}");
    }
}

#[test]
fn a_call_with_no_underscore_is_an_unknown_function() {
    // `ADD(13,29)` parses as an unknown function, and evaluates to an unsupported function.
    let v = eval("ADD(13,29)");
    assert_eq!(mismatch(&v, &E::Unsupported), None, "{v:?}");
}
