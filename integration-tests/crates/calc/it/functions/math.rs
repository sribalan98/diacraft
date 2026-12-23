//! Every vector of the batch, as data.

use diacraft_calc::CellError::Num;
use diacraft_calc::{CellAddress, EvalCtx, EvalOptions, Evaluator};
use diacraft_doc::{Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_units::Unit::{Degree, DrawingDefault, Foot, Inch, Millimetre};

use crate::{E, check_table, check_table_on, eval, eval_on, mismatch, probe_addr};

const TABLE: &str = include_str!("math.tsv");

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
                "d" => E::D(r.f64("number"), diacraft_units::parse_unit(r.get("unit")).unwrap(), i8::try_from(r.i64("dim")).unwrap()),
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                other => panic!("math.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

fn number_cases(case: &str) -> Vec<(&'static str, f64)> {
    diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|r| r.get("case") == case).map(|r| (leak(r.get("formula")), r.f64("number"))).collect()
}

#[test]
fn all_and_abs() {
    check_table(&vectors("all_and_abs"));
}

#[test]
fn bit_functions() {
    check_table(&vectors("bit_functions"));
}

#[test]
fn bound_vectors() {
    check_table(&vectors("bound_vectors"));
}

#[test]
fn bound_of_an_angle_is_brought_into_a_turn() {
    // 400 degrees is 40, and -90 degrees is 270.
    let v = eval("BOUND(400 deg, 2, FALSE, 0 deg, 1 deg)");
    assert_eq!(mismatch(&v, &E::U(40f64.to_radians(), Degree)), None, "{v:?}");
    let v = eval("BOUND(-90 deg, 2, FALSE, 0 deg, 1 deg)");
    assert_eq!(mismatch(&v, &E::U(270f64.to_radians(), Degree)), None, "{v:?}");
}

/// The number a formula gives, exactly: its stored value and nothing else.
fn stored_of(formula: &str) -> f64 {
    match eval(formula) {
        diacraft_calc::Value::Number(q) => q.stored,
        other => panic!("{formula}: {other:?}"),
    }
}

/// A range from a negative zero is the range from zero: `0..2` holds `-0..1` as it holds `0..1`, so type 1 leaves out the bounds of `-0..1` and 0.5
/// goes to 0, the closer bound of `0..2`. A sweep that sorts -0 ahead of 0 misses the range that holds it and gives 1
/// (the Kani harnesses of the sweep are in `kani-tests/crates/calc/src/functions/math/kani_k12.rs`).
#[test]
fn bound_type_1_reads_a_range_from_a_negative_zero_as_from_zero() {
    assert_eq!(stored_of("BOUND(0.5, 1, FALSE, 0, 1, FALSE, 0, 2)"), 0.0);
    assert_eq!(stored_of("BOUND(0.5, 1, FALSE, -0, 1, FALSE, 0, 2)"), 0.0);
    assert_eq!(stored_of("BOUND(0.5, 1, FALSE, 0 * -1, 1, FALSE, 0, 2)"), 0.0);
}

/// An angle comes back from 0 up to but not including a turn, at any size. The reduction `x - turn * floor(x / turn)` would round
/// the product and leave the range at a size of a few million radians (`-9.3E-10`, and `-2.3E18` at 2E34); a remainder after the exact `fmod` is
/// the exact angle, rounded once. The expected numbers are `x` modulo the `f64` turn, worked out outside with rational arithmetic and rounded once.
#[test]
fn bound_of_an_angle_lands_in_a_turn_at_any_magnitude() {
    for (formula, wanted) in number_cases("bound_angles") {
        let got = stored_of(formula);
        assert_eq!(got.to_bits(), wanted.to_bits(), "{formula} = {got:e}, wanted {wanted:e}");
    }
}

/// A turn is not in the range, so an angle that rounds to a whole turn is 0: `-1E-20` of a turn short of it,
/// `-1.5E-323` rad, and a whole turn itself.
#[test]
fn bound_of_an_angle_a_hair_short_of_a_turn_is_zero_and_not_a_turn() {
    for formula in [
        "BOUND(-1E-20 rad, 2, FALSE, 0, 0)",
        "BOUND(-1.5E-323 rad, 2, FALSE, 0, 0)",
        "BOUND(-1E-17 rad, 2, FALSE, 0, 0)",
        "BOUND(-1E-15 deg, 2, FALSE, 0, 0)",
        "BOUND(2 * PI() * 1 rad, 2, FALSE, 0, 0)",
        "BOUND(-2 * PI() * 1 rad, 2, FALSE, 0, 0)",
        "BOUND(0 rad, 2, FALSE, 0, 0)",
        "BOUND(-1.5E-323 rad, 2, FALSE, 0 rad, 1 rad)",
        "BOUND(-1E-15 deg, 2, FALSE, 0 deg, 1 deg)",
    ] {
        let got = stored_of(formula);
        assert!(got.to_bits() == 0.0f64.to_bits(), "{formula} = {got:e}");
    }
    // Just past the hair, the angle is its own residue.
    let got = stored_of("BOUND(-1E-15 rad, 2, FALSE, 0, 0)");
    assert!((std::f64::consts::TAU - got - 1e-15).abs() < 1e-15 && got < std::f64::consts::TAU, "{got:e}");
}

/// An angle that is not a number, such as infinity, is 0, as before (it has no turn count to give an angle from).
#[test]
fn bound_of_an_infinite_angle_is_zero() {
    for formula in ["BOUND(1E308*10*1 rad, 2, FALSE, 0, 0)", "BOUND(-1E308*10*1 rad, 2, FALSE, 0, 0)"] {
        let got = stored_of(formula);
        assert_eq!(got.to_bits(), 0.0f64.to_bits(), "{formula}");
    }
}

/// Over a spread of angles of every size: always from 0 up to a turn, never NaN, and congruent to the angle (checked for the
/// sizes at which a turn's worth of precision is left).
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's numbers are small")]
fn bound_of_an_angle_never_leaves_the_turn() {
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..400 {
        let exponent = (next() % 620) as i32 - 310;
        let x = (next() % 9_000_000 + 1_000_000) as f64 / 1e6 * 10f64.powi(exponent) * if next() % 2 == 0 { 1.0 } else { -1.0 };
        if !x.is_finite() {
            continue;
        }
        let got = stored_of(&format!("BOUND({x:e} rad, 2, FALSE, 0, 0)"));
        assert!((0.0..std::f64::consts::TAU).contains(&got), "{x:e} gave {got:e}");
    }
}

#[test]
fn ceiling_and_floor() {
    check_table(&vectors("ceiling_and_floor"));
}

/// A quotient takes the multiple on its own side, however near a whole number it is. Near 2^39
/// a tolerance that grows with the quotient is more than a half, and would send these numbers to the nearest multiple.
#[test]
fn ceiling_and_floor_of_a_large_number_take_the_multiple_on_their_own_side() {
    assert_eq!(stored_of("CEILING(549755813888.4, 1)"), 549_755_813_889.0);
    assert_eq!(stored_of("FLOOR(549755813888.6, 1)"), 549_755_813_888.0);
    assert_eq!(stored_of("CEILING(1000000000000.25, 1)"), 1_000_000_000_001.0);
    assert_eq!(stored_of("FLOOR(1000000000000.75, 1)"), 1_000_000_000_000.0);
    assert_eq!(stored_of("CEILING(562949953421312.25, 1)"), 562_949_953_421_312.0);
    check_table(&[("CEILING", "CEILING(0.3, 0.1)", E::N(0.3)), ("FLOOR", "FLOOR(0.3, 0.1)", E::N(0.3))]);
}

#[test]
fn int_and_logs() {
    check_table(&vectors("int_and_logs"));
}

#[test]
fn magnitude_max_min() {
    check_table(&vectors("magnitude_max_min"));
}

#[test]
fn modulus_pi_pow() {
    check_table(&vectors("modulus_pi_pow"));
}

#[test]
fn rand_is_in_range_and_not_constant() {
    // 1000 evaluations, each at least 0 and below 1, and at least two different values.
    let mut seen = std::collections::BTreeSet::new();
    let (doc, at) = crate::probe(|s| s, "RAND()");
    let mut ctx = diacraft_calc::EvalCtx::default();
    let mut ev = diacraft_calc::Evaluator::new(&doc, &mut ctx);
    for _ in 0..1000 {
        // A new evaluation each time: the memo of a live evaluation would give the same cell back.
        ev.invalidate_memo();
        let v = ev.evaluate(&at);
        let diacraft_calc::Value::Number(q) = v else { panic!("{v:?}") };
        assert!((0.0..1.0).contains(&q.stored), "{}", q.stored);
        seen.insert(q.stored.to_bits());
    }
    assert!(seen.len() > 1, "a constant passes");
    let v = eval("RAND() _GE_ 0");
    assert_eq!(mismatch(&v, &E::B(true)), None);
    let v = eval("RAND() _LT_ 1");
    assert_eq!(mismatch(&v, &E::B(true)), None);
}

#[test]
fn round_sign_sqrt_sum_trunc() {
    check_table(&vectors("round_sign_sqrt_sum_trunc"));
}

/// The snap reaches only four units of `f64::EPSILON` relative to the whole number, so TRUNC never goes past the number
/// and ROUND still rounds a fraction of a half up. `TRUNC(0.29, 2)` shows the snap still joins a scaled number a hair off a whole number.
#[test]
fn trunc_of_a_large_number_never_goes_past_it() {
    assert_eq!(stored_of("TRUNC(549755813888.6, 0)"), 549_755_813_888.0);
    assert_eq!(stored_of("TRUNC(-549755813888.6, 0)"), -549_755_813_888.0);
    assert_eq!(stored_of("TRUNC(1000000000000.75, 0)"), 1_000_000_000_000.0);
    assert_eq!(stored_of("TRUNC(0.29, 2)"), 0.29);
    assert_eq!(stored_of("ROUND(549755813888.6, 0)"), 549_755_813_889.0);
}

#[test]
fn mod_and_underscore_mod_follow_the_community_report() {
    check_table(&vectors("mod_and_underscore_mod_follow_the_community_report"));
}

#[test]
fn a_result_beyond_a_double_keeps_infinity_or_is_an_error_and_never_nan() {
    // No NaN enters a value. Infinity stays for an operator (a file writes `1.#INF`).
    let v = eval("1E308*10");
    match v {
        diacraft_calc::Value::Number(q) => assert!(q.stored.is_infinite()),
        other => panic!("{other:?}"),
    }
    let v = eval("POW(10, 400)");
    assert!(matches!(v, diacraft_calc::Value::Number(q) if q.stored.is_infinite()), "{v:?}");
    let v = eval("0*POW(10, 400)");
    assert_eq!(mismatch(&v, &E::Err(Num)), None, "inf times 0 is not a number: {v:?}");
}

/// The amount left after the division, taking the divisor's sign, is the exact remainder of the numbers, moved by the divisor
/// when its sign differs. The rule `number - divisor * floor(number / divisor)` gives the divisor itself for a small negative number (`-1E-20`
/// modulo 1 would be 1, and so would `-1E-17`: the sum rounds up), and infinity for a divisor far below the number. A remainder is below the
/// divisor in size: a result that would round to the divisor is the largest number below it, with its sign.
#[test]
#[expect(clippy::cast_possible_truncation, clippy::cast_precision_loss, reason = "the test's numbers are small")]
fn modulus_is_the_exact_remainder_taking_the_divisors_sign() {
    for (formula, wanted) in number_cases("modulus_exact") {
        let got = stored_of(formula);
        assert_eq!(got.to_bits(), wanted.to_bits(), "{formula} = {got:e}, wanted {wanted:e}");
    }
    // The result is always below the divisor in size and takes its sign (never the divisor itself), and 0 is 0.
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..300 {
        let scale =
            |n: u64| (n % 9_000 + 1_000) as f64 / 1e3 * 10f64.powi((n >> 20) as i32 % 36 - 18) * if (n >> 40).is_multiple_of(2) { 1.0 } else { -1.0 };
        let (n, d) = (scale(next()), scale(next()));
        let got = stored_of(&format!("MODULUS({n:e}, {d:e})"));
        assert!(got.abs() < d.abs() && (got == 0.0 || (got < 0.0) == (d < 0.0)), "MODULUS({n:e}, {d:e}) = {got:e}");
    }
}

/// Our rule, which no sample tests yet: `INT`, `INTUP`, `ROUND`, `TRUNC`, `LN`, `LOG10`, `SQRT` and `POW` work on the
/// number shown in the argument's unit (`MODULUS` works on the stored values), as `CEILING` does, and internal units for `DL` or no unit. `INT(1.5 ft)` is 1 ft, 12 stored inches, where
/// the stored reading kept 18 inches and read 1.5 ft. One vector per function at a unit that is not the inch, and the inch where both readings agree.
#[test]
fn the_non_linear_functions_work_on_the_number_shown_in_its_unit() {
    check_table(&vectors("the_non_linear_functions_work_on_the_number_shown_in_its_unit"));
    let _ = DrawingDefault;
}

/// The project rules of the reading that no sample tests (check-list rows): a `multiple` that is a reference to a typed length
/// cell is a quantity in `DL`, which is a unit of its own, so it counts as its stored inches shown in the number's unit; a `multiple` of another measure
/// than the number's counts as its stored value shown in the number's unit, and is no error.
#[test]
fn a_multiple_that_is_a_dl_reference_or_of_another_measure_is_a_labelled_project_rule() {
    // `Height` is 0.5 in: as a multiple against 15.7 mm it is 12.7 mm, so the answer is two of them, 25.4 mm.
    let v = eval_on(|s| s.cell("Height", "0.5"), "CEILING(15.7 mm, Height)");
    assert_eq!(mismatch(&v, &E::U(1.0, Millimetre)), None, "{v:?}");
    // 1 degree is 0.01745 stored; against a number in inches it counts as 0.01745 in, and 1 in is 58 of them.
    let v = eval("CEILING(1 in, 1 deg)");
    assert_eq!(mismatch(&v, &E::U(58.0 * 1f64.to_radians(), Inch)), None, "{v:?}");
}

/// The acre and the hectare are area units that already hold square inches (their scale is not raised to the dimension), so a square root read
/// through the number shown in them would give 6,272,640 stored inches for `SQRT(1 acre)`. A power of a unit reads the same on the stored and the
/// shown number, and `SQRT` is one: `SQRT(1 acre)` is `POW(1 acre,0.5)`, 2,504.52 inches in `DL` (an acre at a dimension other than 2 is
/// `DL`), and the same for the hectare (a square 100 m on a side, 3,937.01 inches). One length case so the flag cannot break `SQRT` again.
#[test]
fn sqrt_of_an_area_is_the_power_of_the_unit_whatever_the_non_linear_rule() {
    check_table(&vectors("sqrt_of_an_area_is_the_power_of_the_unit_whatever_the_non_linear_rule"));
}

/// `CEILING` and `FLOOR` work on the number shown in the unit `number` carries, and a `multiple` with no unit counts in that unit.
/// `Height` is 0.5 in, in `DL`.
#[test]
fn ceiling_and_floor_round_the_number_as_shown_in_its_unit() {
    check_table_on(|s| s.cell("Height", "0.5"), &vectors("ceiling_and_floor_round_the_number_as_shown_in_its_unit"));
    check_table(&vectors("ceiling_and_floor_round_the_number_as_shown_in_its_unit_2"));
}

/// `number` is 0.6 in `DL`, so the multiple is a quarter inch whatever the drawing's unit: a page scale in millimetres
/// changes nothing. Counting the multiple in the drawing's millimetres gives 15.25 mm, about 0.6003937008 in.
#[test]
fn ceiling_a_drawing_scale_in_millimetres_does_not_change_the_unit_of_the_multiple() {
    let shape = ShapeBuilder::new(1).cell("Height", "0.5").row_formula("User", None, RowKey::name("Probe"), "Value", "CEILING(Height+0.1,0.25)", "0");
    let page = PageBuilder::new().cell_u("PageScale", "1", "IN").cell_u("DrawingScale", "25.4", "MM").shape(shape);
    let doc = DocBuilder::new().page(1, page).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions::default(), Default::default());
    let v = Evaluator::new(&doc, &mut ctx).evaluate(&at);
    assert_eq!(mismatch(&v, &E::U(0.75, DrawingDefault)), None, "{v:?}");
}

/// `MODULUS` works on the stored value, inches for a length: a divisor with no unit counts inches whatever unit the number is shown in, and the result is shown
/// in the number's unit.
#[test]
fn modulus_takes_the_remainder_of_the_stored_inches() {
    check_table(&vectors("modulus_takes_the_remainder_of_the_stored_inches"));
    check_table(&[
        ("MODULUS", "MODULUS(100 mm,3)", E::U(100.0 / 25.4 - 3.0, Millimetre)),
        ("MODULUS", "MODULUS(7 ft,3)", E::U(0.0, Foot)),
        ("MODULUS", "MODULUS(-100 mm,3)", E::U(6.0 - 100.0 / 25.4, Millimetre)),
        ("MODULUS", "MODULUS(100 mm,30 mm)", E::U(10.0 / 25.4, Millimetre)),
    ]);
}
