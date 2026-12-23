//! Numbers at the edges of the evaluator: an overflowed unit power, NaN leaving a function, and the range folds.

use std::f64::consts::TAU;

use diacraft_calc::{CellError, Value, decode, encode};
use diacraft_units::{Quantity, Unit};

use crate::{E, eval, mismatch};

#[test]
fn a_zero_literal_at_a_power_that_overflows_its_unit_is_zero() {
    let v = eval("0 MI^127");
    match v {
        Value::Number(q) => {
            assert_eq!(q.stored, 0.0, "{q:?}");
            assert_eq!((q.unit, q.dim()), (Unit::Mile, 127));
            assert_eq!(q.shown(), 0.0);
        }
        other => panic!("0 MI^127 is {other:?}"),
    }
    // A function given that zero sees zero, not a number that is not one.
    let bounded = eval("BOUND(0 MI^127, 2, FALSE, 0, 1)");
    match bounded {
        Value::Number(q) => {
            assert_eq!(q.stored, 0.0, "{q:?}");
            assert_eq!((q.unit, q.dim()), (Unit::Mile, 127));
        }
        other => panic!("BOUND(0 MI^127, 2, FALSE, 0, 1) is {other:?}"),
    }
}

#[test]
fn a_unit_power_whose_value_fits_is_finite() {
    let v = eval("1E-300 KM^127");
    match v {
        Value::Number(q) => {
            assert!(q.stored.is_finite(), "{q:?}");
            assert_eq!((q.unit, q.dim()), (Unit::Kilometre, 127));
            let base = Unit::Kilometre.base_per_unit();
            let want = (1e-300 * base.powi(63)) * base.powi(64);
            assert!(want.is_finite() && want > 0.0, "{want:e}");
            assert!((q.stored / want - 1.0).abs() < 1e-12, "{} vs {want:e}", q.stored);
        }
        other => panic!("1E-300 KM^127 is {other:?}"),
    }
}

#[test]
fn a_saved_multidimensional_zero_reads_back_as_zero() {
    let zero = Value::Number(Quantity::with_dim(0.0, Unit::Mile, 127));
    let saved = encode(&zero).expect("a multidimensional zero encodes");
    assert_eq!((saved.v.as_str(), saved.u.as_deref()), ("0MI^127", Some("MULTIDIM")));
    match decode(&saved.v, saved.u.as_deref(), None) {
        Value::Number(q) => {
            assert_eq!(q.stored, 0.0, "{q:?}");
            assert_eq!((q.unit, q.dim()), (Unit::Mile, 127));
            assert_eq!(q.shown(), 0.0);
        }
        other => panic!("decoded {} is {other:?}", saved.v),
    }
}

#[test]
fn no_function_gives_a_number_that_is_not_one() {
    // `0 * 1E308*10` is 0 times an infinity: a number that is not one, which a function must turn into `#NUM!`.
    let poison = "MAGNITUDE(0, 1E308*10, 1, 1)";
    for formula in [
        poison.to_owned(),
        format!("BOUND({poison}, 0, FALSE, 1, 10)"),
        format!("CY({poison})"),
        format!("PNT({poison}, 0)"),
        format!("NURBS(2, 3, 0, 0, {poison}, 0, 0, 0)"),
    ] {
        let v = eval(&formula);
        assert_eq!(mismatch(&v, &E::Err(CellError::Num)), None, "{formula}: {v:?}");
    }
}

#[test]
fn magnitude_of_large_parts_is_their_length() {
    let cases = [("MAGNITUDE(1, 1E200, 1, 1E200)", 1e200_f64, 1e200_f64), ("MAGNITUDE(1, -3E200, 1, 4E200)", -3e200_f64, 4e200_f64)];
    for (formula, x, y) in cases {
        let want = x.hypot(y);
        match eval(formula) {
            Value::Number(q) => {
                assert!(q.stored.is_finite(), "{formula}: {q:?}");
                assert!((q.stored / want - 1.0).abs() < 1e-12, "{formula} = {:e}, wanted {want:e}", q.stored);
            }
            other => panic!("{formula}: {other:?}"),
        }
    }
}

#[test]
fn ceiling_and_floor_of_a_tiny_multiple_stay_next_to_the_number() {
    for (formula, want) in [("CEILING(1, 1E-320)", 1.0), ("FLOOR(1, 1E-320)", 1.0), ("CEILING(-1, -1E-320)", -1.0), ("FLOOR(-1, -1E-320)", -1.0)] {
        match eval(formula) {
            Value::Number(q) => {
                assert!(q.stored.is_finite(), "{formula}: {q:?}");
                assert!((q.stored - want).abs() <= 1e-9, "{formula}: {} wanted {want}", q.stored);
            }
            other => panic!("{formula}: {other:?}"),
        }
    }
}

#[test]
fn ang360_lands_in_a_turn_for_a_large_angle() {
    let cases: [(&str, f64); 4] = [
        ("ANG360(1E300 rad)", 5.559758606652565),
        ("ANG360(-1E300 rad)", 0.7234267005270212),
        ("ANG360(1.7976931348623157E308 rad)", 0.5806531521201137),
        ("ANG360(-1.7976931348623157E308 rad)", 5.7025321550594725),
    ];
    for (formula, want) in cases {
        match eval(formula) {
            Value::Number(q) => {
                assert!((0.0..TAU).contains(&q.stored), "{formula} = {:e}", q.stored);
                assert_eq!(q.stored.to_bits(), want.to_bits(), "{formula} = {:e}, wanted {want:e}", q.stored);
            }
            other => panic!("{formula}: {other:?}"),
        }
    }
    for formula in ["ANG360(1E308*10*1 rad)", "ANG360(-1E308*10*1 rad)"] {
        match eval(formula) {
            Value::Number(q) => assert_eq!(q.stored, 0.0, "{formula}: {q:?}"),
            other => panic!("{formula}: {other:?}"),
        }
    }
}
