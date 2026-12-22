//! Kani proofs of the numbers a spline is read from: its degree ([`degree_of`]), the points a piece is checked at ([`checks_for`]), the work a
//! sample is charged ([`NurbsCurve`]'s `sample`) and its knots ([`padded_knots`]).
//!
//! **The fall of a knot** is stated in steps, one step being the next number an `f64` holds, so that no harness repeats the code's
//! product. A knot below the one before it, `prev`, counts as equal when it falls by a relative 1E-9 of `prev` (an absolute 1E-9 where
//! `prev` is within 1 of 0). From 1 up, that is 4,503,600 to 9,007,199 steps, by the place of `prev` between two powers of two: up to
//! 4,503,599 steps always count as equal and 9,007,200 never do, and what is between them is not stated. Within 1 the cut is stated exactly.

use super::{CurveProblem, NurbsCurve, checks_for, degree_of, padded_knots};
use crate::rules::{KNOT_ROUNDING, MAX_DEGREE};

/// The harness of the law of [`sample_once`] for one degree and any budget. The bound is the degree's points and two.
macro_rules! sample_law {
    ($name:ident, $degree:literal, $bound:literal) => {
        #[kani::proof]
        #[kani::unwind($bound)]
        fn $name() {
            let before: u64 = kani::any();
            sample_once($degree, before);
            kani::cover!(before == 0, "nothing left");
            kani::cover!(before == 2 * ($degree + 1) * ($degree + 1), "just enough");
            kani::cover!(before == u64::MAX, "the largest budget");
        }
    };
}

sample_law!(a_sample_of_degree_1_takes_its_cost_or_nothing, 1, 4);
sample_law!(a_sample_of_degree_3_takes_its_cost_or_nothing, 3, 6);
sample_law!(a_sample_of_degree_25_takes_its_cost_or_nothing, 25, 28);

/// The harness of the law of [`one_knot`] for one degree and any knot. The bound is the knots of the spline and one.
macro_rules! last_knot_law {
    ($name:ident, $degree:literal, $bound:literal) => {
        #[kani::proof]
        #[kani::unwind($bound)]
        fn $name() {
            let knot: f64 = kani::any();
            one_knot(knot, $degree);
            kani::cover!(knot == -2.5, "a knot below 0");
            kani::cover!(knot.is_nan(), "a knot that is no number");
        }
    };
}

last_knot_law!(the_last_knot_is_repeated_once_at_degree_1, 1, 4);
last_knot_law!(the_last_knot_is_repeated_3_times_at_degree_3, 3, 6);

/// Any finite number.
fn any_finite() -> f64 {
    let v: f64 = kani::any();
    kani::assume(v.is_finite());
    v
}

/// The place of a finite number in the order of all of them, 0 for both zeros: two numbers next to each other are one apart.
fn place(v: f64) -> i128 {
    let magnitude = i128::from(v.to_bits() & !(1 << 63));
    if v.is_sign_negative() { -magnitude } else { magnitude }
}

// ---- the degree -------------------------------------------------------------------------------------------------------------

/// A degree is read only from a finite number, is 1 to 25, and is within 1E-9 of the number.
#[kani::proof]
fn a_degree_read_is_from_1_to_25_and_within_rounding_of_the_number() {
    let v: f64 = kani::any();
    let read = degree_of(v);
    if let Ok(d) = read {
        assert!(v.is_finite());
        assert!((1..=MAX_DEGREE).contains(&d));
        assert!((v - d as f64).abs() <= 1e-9);
    } else {
        assert!(read == Err(CurveProblem::BadDegree));
    }
    kani::cover!((read == Ok(1)) & (v < 1.0), "just under 1");
    kani::cover!((read == Ok(MAX_DEGREE)) & (v > 25.0), "just over 25");
    kani::cover!(read.is_err() & (v > 2.0) & (v < 3.0), "between two degrees");
    kani::cover!(read.is_err() & (v == 0.0), "a degree of 0");
    kani::cover!(read.is_err() & (v == 26.0), "a degree of 26");
    kani::cover!(read.is_err() & v.is_nan(), "not a number");
}

/// Every number within 1E-9 of a whole number from 1 to 25 is read as that degree.
#[kani::proof]
fn every_number_within_rounding_of_a_degree_is_read_as_it() {
    let d: u8 = kani::any();
    kani::assume((1..=25).contains(&d));
    let v = any_finite();
    kani::assume((v - f64::from(d)).abs() <= 1e-9);
    assert!(degree_of(v) == Ok(usize::from(d)));
    kani::cover!((d == 3) & (v == 3.0), "a cubic");
    kani::cover!((d == 25) & (v < 25.0), "just under 25");
}

// ---- the checks and the work ------------------------------------------------------------------------------------------------

/// A piece is checked at `degree` points for a rational curve, and at `degree - 3` and never fewer than one for a polynomial one; so a curve
/// of any degree from 1 is checked at one point at least and at no more than its degree.
#[kani::proof]
fn a_piece_is_checked_at_one_point_at_least_and_no_more_than_its_degree() {
    let degree: usize = kani::any();
    let rational: bool = kani::any();
    let checks = checks_for(degree, rational);
    if rational {
        assert!(checks == degree);
    } else if degree > 4 {
        assert!(checks.checked_add(3) == Some(degree));
    } else {
        assert!(checks == 1);
    }
    if degree >= 1 {
        assert!((1..=degree).contains(&checks));
    }
    kani::cover!(!rational & (degree == 5) & (checks == 2), "a polynomial curve of degree 5");
    kani::cover!(rational & (degree == MAX_DEGREE), "a rational curve of the highest degree");
}

/// A sample of a curve of degree `degree`, asked with `before` left of the budget, costs `2 (degree + 1)^2`, taken off before anything is worked
/// out; a budget with less left is refused and stays as it was, so it never wraps.
fn sample_once(degree: usize, before: u64) {
    let n = degree as u64 + 1;
    let cost = 2 * n * n;
    // A curve with no points: its sample is paid for, and then finds nothing to work out.
    let curve = NurbsCurve { degree, points: Vec::new(), weights: Vec::new(), knots: Vec::new() };
    let mut budget = before;
    let refusal = curve.sample(0, 0.0, &mut budget).err();
    if before >= cost {
        assert!(refusal == Some(CurveProblem::NotFinite));
        assert!(budget == before - cost);
    } else {
        assert!(refusal == Some(CurveProblem::TooMuchWork));
        assert!(budget == before);
    }
}

/// For every degree from 1 to 25, a budget of one less than the cost is refused and kept.
#[kani::proof]
#[kani::unwind(28)]
fn a_budget_one_short_of_a_sample_is_refused_at_every_degree() {
    for degree in 1..=MAX_DEGREE {
        let n = degree as u64 + 1;
        sample_once(degree, 2 * n * n - 1);
    }
}

// ---- the knots --------------------------------------------------------------------------------------------------------------

/// One knot of a spline of degree `degree`: it is repeated as many times as the degree, or refused where it is no finite number.
fn one_knot(knot: f64, degree: usize) {
    match padded_knots(&[knot], degree) {
        Ok(knots) => {
            assert!(knot.is_finite());
            assert!(knots.len() == 1 + degree);
            for k in &knots {
                assert!(k.to_bits() == knot.to_bits());
            }
        }
        Err(why) => {
            assert!(!knot.is_finite() & (why == CurveProblem::NotFinite));
        }
    }
}

/// A knot at 2.5 is repeated as many times as the degree for every degree from 1 to 25, and a list of no knots is refused. (A knot of any value at
/// degree 25 runs the solver out of memory.)
#[kani::proof]
#[kani::unwind(28)]
fn the_last_knot_is_repeated_as_many_times_as_the_degree() {
    for degree in 1..=MAX_DEGREE {
        one_knot(2.5, degree);
    }
    assert!(padded_knots(&[], 3) == Err(CurveProblem::CountMismatch));
}

/// Two knots `prev` and `next` of a spline of degree 2. They are refused only for a number that is not finite or a fall; otherwise the first is
/// kept, the second is kept or, where it falls, taken as the first, and the last is repeated twice. True if they were taken.
fn two_knots(prev: f64, next: f64) -> bool {
    match padded_knots(&[prev, next], 2) {
        Ok(knots) => {
            assert!(prev.is_finite() & next.is_finite());
            let last = if next < prev { prev } else { next };
            assert!(knots.len() == 4);
            assert!(knots[0].to_bits() == prev.to_bits());
            assert!(knots[1].to_bits() == last.to_bits());
            assert!((knots[2].to_bits() == last.to_bits()) & (knots[3].to_bits() == last.to_bits()));
            true
        }
        Err(CurveProblem::KnotsFall) => {
            assert!(prev.is_finite() & next.is_finite() & (next < prev));
            false
        }
        Err(why) => {
            assert!(why == CurveProblem::NotFinite);
            assert!(!(prev.is_finite() & next.is_finite()));
            false
        }
    }
}

/// Two knots of any value: the laws of [`two_knots`], and knots that do not fall are always taken.
#[kani::proof]
#[kani::unwind(6)]
fn two_knots_are_kept_or_the_second_is_taken_as_the_first() {
    let (prev, next): (f64, f64) = kani::any();
    let taken = two_knots(prev, next);
    assert!(taken | !(prev.is_finite() & next.is_finite() & (prev <= next)));
    kani::cover!(taken & (prev < next), "knots that rise");
    kani::cover!(taken & (next < prev), "a fall within rounding");
    kani::cover!(!taken & prev.is_finite() & next.is_finite(), "a fall past rounding");
    kani::cover!(!taken & next.is_infinite(), "an infinite knot");
}

/// After a knot within 1 of 0, one that falls is refused exactly when it falls by more than 1E-9.
#[kani::proof]
#[kani::unwind(6)]
fn after_a_knot_within_1_of_0_a_fall_is_refused_exactly_past_the_rounding() {
    let (prev, next) = (any_finite(), any_finite());
    kani::assume((prev.abs() <= 1.0) & (next < prev));
    let taken = two_knots(prev, next);
    assert!(taken == (prev - next <= KNOT_ROUNDING));
    kani::cover!(taken & (prev == 1.0), "a fall within rounding from 1");
    kani::cover!(!taken & (next > 0.0), "a fall past rounding");
}

/// After a knot 1 or more from 0, one that falls by up to 4,503,599 steps is taken as equal.
#[kani::proof]
#[kani::unwind(6)]
fn after_a_knot_past_1_a_fall_of_up_to_4503599_steps_is_equal() {
    let (prev, next) = (any_finite(), any_finite());
    kani::assume((prev.abs() >= 1.0) & (next < prev));
    kani::assume(place(prev) - place(next) <= 4_503_599);
    assert!(two_knots(prev, next));
    kani::cover!(prev == 1.0, "from 1");
    kani::cover!(prev == -2.0, "from below 0");
}

/// After a knot 1 or more from 0, one that falls by 9,007,200 steps or more is refused, however far it falls.
#[kani::proof]
#[kani::unwind(6)]
fn after_a_knot_past_1_a_fall_of_9007200_steps_or_more_is_refused() {
    let (prev, next) = (any_finite(), any_finite());
    kani::assume((prev.abs() >= 1.0) & (next < prev));
    kani::assume(place(prev) - place(next) >= 9_007_200);
    assert!(!two_knots(prev, next));
    kani::cover!((prev == 1.0) & (next > 0.9), "just past the rounding");
    kani::cover!((prev == f64::MAX) & (next == f64::MIN), "a fall too far for a number to hold");
}

/// Three finite knots of a spline of degree 2: the knots taken never fall, the last is repeated twice, and each is the one listed or the one
/// before it; they are refused only where one falls below one listed before it.
#[kani::proof]
#[kani::unwind(6)]
fn three_knots_taken_never_fall() {
    let listed = [any_finite(), any_finite(), any_finite()];
    let read = padded_knots(&listed, 2);
    if let Ok(knots) = &read {
        assert!(knots.len() == 5);
        assert!(knots[0].to_bits() == listed[0].to_bits());
        for i in 1..3 {
            assert!(knots[i - 1] <= knots[i]);
            assert!((knots[i].to_bits() == listed[i].to_bits()) | (knots[i].to_bits() == knots[i - 1].to_bits()));
        }
        assert!((knots[3].to_bits() == knots[2].to_bits()) & (knots[4].to_bits() == knots[2].to_bits()));
    } else {
        assert!(read == Err(CurveProblem::KnotsFall));
        assert!((listed[1] < listed[0]) | (listed[2] < listed[1]) | (listed[2] < listed[0]));
    }
    kani::cover!(read.is_ok() & (listed[1] < listed[0]) & (listed[2] < listed[1]), "two falls within rounding");
    kani::cover!(read.is_err() & (listed[0] < listed[1]), "a fall at the third knot");
}
