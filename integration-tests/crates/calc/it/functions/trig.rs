//! Every vector of the batch, as data. An expected number is computed from the angle in the vector, so that the
//! row says what it expects; the "page" values the spec prints to four digits are the same numbers.

use crate::{E, check_table, eval, mismatch};

const TABLE: &str = include_str!("trig.tsv");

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
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                other => panic!("trig.tsv: unknown result {other:?}"),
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
fn special_angles_are_not_snapped() {
    // Within 1E-20 of what a double gives, which no snap to 0 meets; and the tangent of 90 degrees is a huge finite number.
    let near = |f: &str, want: f64, within: f64| {
        let v = eval(f);
        let diacraft_calc::Value::Number(q) = v else { panic!("{f}: {v:?}") };
        assert!((q.stored - want).abs() <= within, "{f}: {} vs {want}", q.stored);
        assert!(q.stored != 0.0 || want == 0.0, "{f} snapped to zero");
    };
    near("COS(90 deg)", 6.123233995736766e-17, 1e-20);
    near("SIN(180 deg)", 1.2246467991473532e-16, 1e-20);
    near("TAN(90 deg)", 1.633123935319537e16, 1e3);
}

#[test]
fn inverse_functions() {
    check_table(&vectors("inverse_functions"));
    // The printed number: 0.5070985 stored, and 29.0546 degrees shown.
    let v = eval("ATAN2(1.25,2.25)");
    let diacraft_calc::Value::Number(q) = v else { panic!() };
    assert!((q.stored - 0.5070985).abs() < 1e-7, "{}", q.stored);
    assert!((q.shown().to_degrees() - 29.0546).abs() < 1e-4);
}

#[test]
fn ang360_units_and_ranges() {
    check_table(&vectors("ang360_units_and_ranges"));
}

#[test]
fn the_sine_family() {
    check_table(&vectors("the_sine_family"));
    // The spec's printed values, to the digits it prints.
    let printed = |f: &str, want: f64| {
        let diacraft_calc::Value::Number(q) = eval(f) else { panic!("{f}") };
        assert!((q.stored - want).abs() < 5e-5, "{f}: {} vs {want}", q.stored);
    };
    printed("COS(45 deg)", std::f64::consts::FRAC_1_SQRT_2);
    printed("SIN(45 deg)", std::f64::consts::FRAC_1_SQRT_2);
    printed("COSH(45 deg)", 1.3246);
    printed("SINH(45 deg)", 0.8687);
    printed("TANH(-45 deg)", -0.6558);
}

/// A finite number above 1E+15 and no error.
#[test]
fn tan_at_a_quarter_turn_is_finite_and_huge() {
    let v = eval("TAN(90 deg)");
    let diacraft_calc::Value::Number(q) = v else { panic!("{v:?}") };
    assert!(q.stored.is_finite() && q.stored > 1e15);
}

#[test]
fn deg_and_rad() {
    check_table(&vectors("deg_and_rad"));
    let _ = mismatch;
}
