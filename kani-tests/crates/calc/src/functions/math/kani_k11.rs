//! Kani proofs of the fuzz `CEILING`, `FLOOR`, `TRUNC` and `ROUND` give a number: [`snapped`], the snap [`quotient`] makes after its division and
//! `round_to` after its scaling, over the classes of the number `r`.
//!
//! **What the snap does.** It gives `r`, or the whole number nearest it when `r` is within its reach, 4 x 2^-52 x that number (x 1 when the number is
//! 0). It does not truncate toward zero. `to_multiple` and `round_to` take the ceiling, the floor, the whole part or the
//! nearest whole number of what it gives. Past the reach a number stays as it is, so `CEILING(549755813888.4, 1)` goes to the whole number above.
//!
//! The harnesses do no float arithmetic of their own. The steps are a difference of bits, as whole numbers, and a law that names the nearest whole
//! number calls `round`, the code's own primitive, on the same number.

use super::snapped;

/// 2^52: from here every number is whole.
const TWO_52: f64 = 4_503_599_627_370_496.0;

/// 2^49: from here the reach is at least a half.
const TWO_49: f64 = 562_949_953_421_312.0;

/// How many steps the reach of the whole number `whole` (at least 1 in size) holds, toward 0 and away from it. The reach is 4 x 2^-52 x `whole`, and
/// a step of its binade is 2^-52 x the power of two that starts it: so 4 steps for each whole time `whole` holds that power, and a part of 4 for the
/// rest, the two highest bits of its fraction. Below a power of two a step is half as wide, and the reach holds 8.
fn reach_in_steps(whole: f64) -> (i64, i64) {
    let fraction = whole.to_bits() & ((1 << 52) - 1);
    let away = 4 + (fraction >> 50) as i64;
    (if fraction == 0 { 8 } else { away }, away)
}

/// Every number comes out as itself or as its nearest whole number, NaN included.
#[kani::proof]
fn a_snapped_number_is_the_number_or_its_nearest_whole_number() {
    let r: f64 = kani::any();
    let q = snapped(r);
    assert!((q.to_bits() == r.to_bits()) | (q.to_bits() == r.round().to_bits()));
    kani::cover!((r == 2.999_999_999_999_999_6) & (q == 3.0), "0.3 / 0.1, a step below 3, counts as 3");
    kani::cover!((r == 28.999_999_999_999_996) & (q == 29.0), "0.29 * 100, a step below 29, counts as 29");
    kani::cover!((r > 2.5) & (r < 2.999) & (q == r), "a fraction stays");
}

/// `ROUND` gives the same with the snap or without it, for every number.
#[kani::proof]
fn rounding_a_snapped_number_is_rounding_the_number() {
    let r: f64 = kani::any();
    let (with, without) = (snapped(r).round(), r.round());
    assert!((with.to_bits() == without.to_bits()) | (with.is_nan() & without.is_nan()));
    kani::cover!((r == 549_755_813_888.6) & (with == 549_755_813_889.0), "2^39 and 0.6 rounds up");
    kani::cover!((r == -2.5) & (with == -3.0), "a half rounds away from 0");
}

/// NaN stays NaN, and an infinity and every number of 2^52 or more stay as they are, bit for bit.
#[kani::proof]
fn nan_an_infinity_and_every_number_of_2_to_the_52_or_more_stay_as_they_are() {
    let r: f64 = kani::any();
    kani::assume(r.is_nan() | (r.abs() >= TWO_52));
    let q = snapped(r);
    if r.is_nan() {
        assert!(q.is_nan());
    } else {
        assert!(q.to_bits() == r.to_bits());
    }
    kani::cover!(r == f64::NEG_INFINITY, "minus infinity");
    kani::cover!(r == TWO_52, "2^52");
}

/// Every whole number an `i64` makes stays as it is: "a number already on a multiple stays there".
#[kani::proof]
fn every_whole_number_stays_as_it_is() {
    let k: i64 = kani::any();
    let r = k as f64;
    assert!(snapped(r).to_bits() == r.to_bits());
    kani::cover!(k == 3, "3");
    kani::cover!(k == i64::MIN, "the least i64");
}

/// Below a half, a number counts as 0, of its own sign, exactly when it is within 4 x 2^-52 of 0 (the reach of 0 is that of 1); otherwise it stays as
/// it is.
#[kani::proof]
fn below_a_half_a_number_counts_as_0_exactly_within_4_epsilon() {
    const REACH: f64 = 4.0 * f64::EPSILON;
    let r: f64 = kani::any();
    kani::assume(r.abs() < 0.5);
    let q = snapped(r);
    if r.abs() <= REACH {
        let zero = if r.is_sign_negative() { -0.0f64 } else { 0.0 };
        assert!(q.to_bits() == zero.to_bits());
    } else {
        assert!(q.to_bits() == r.to_bits());
    }
    kani::cover!((r == -REACH) & (q.to_bits() == (-0.0f64).to_bits()), "the reach below 0 counts as -0");
    kani::cover!((r.to_bits() == REACH.to_bits() + 1) & (q == r), "a step past the reach stays");
    kani::cover!((r == 1e-12) & (q == r), "1E-12 stays");
}

/// From a half to 2^49, a number counts as its nearest whole number exactly when it is no more steps from it than [`reach_in_steps`] says, and
/// otherwise stays as it is.
#[kani::proof]
fn from_a_half_to_2_to_the_49_a_number_counts_as_its_nearest_whole_number_exactly_within_4_to_8_steps() {
    let r: f64 = kani::any();
    kani::assume((r.abs() >= 0.5) & (r.abs() < TWO_49));
    let q = snapped(r);
    let whole = r.round();
    // The two have one sign, so the difference of their bits is the steps from the whole number away from 0, and below 0 toward it.
    let steps = r.to_bits().wrapping_sub(whole.to_bits()) as i64;
    let (toward, away) = reach_in_steps(whole);
    if (-toward <= steps) & (steps <= away) {
        assert!(q.to_bits() == whole.to_bits());
    } else {
        assert!(q.to_bits() == r.to_bits());
    }
    kani::cover!((r == 549_755_813_888.4) & (q == r), "2^39 and 0.4 stays, so CEILING takes it up");
    kani::cover!((r == -1_000_000_000_000.75) & (q == r), "minus 1E12 and 0.75 stays, so TRUNC takes it to -1E12");
    kani::cover!((whole == 8.0) & (steps == -8) & (q == whole), "8 steps below a power of two counts");
    kani::cover!((whole == 8.0) & (steps == -9) & (q == r), "9 steps below it stays");
    kani::cover!((whole == -8.0) & (steps == 5) & (q == r), "5 steps past a power of two stays");
    kani::cover!((whole == 7.0) & (steps == 7) & (q == whole), "7 steps past 7 counts");
    kani::cover!((r > TWO_49 / 2.0) & (steps == 5) & (q == r), "the last binade still keeps a number past the reach");
}

/// From 2^49 to 2^52 every number counts as its nearest whole number, as the reach is at least a half there: so `CEILING` and `FLOOR` give the nearest
/// multiple, not the one on their side.
#[kani::proof]
fn from_2_to_the_49_to_2_to_the_52_every_number_counts_as_its_nearest_whole_number() {
    let r: f64 = kani::any();
    kani::assume((r.abs() >= TWO_49) & (r.abs() < TWO_52));
    assert!(snapped(r).to_bits() == r.round().to_bits());
    kani::cover!(r == 562_949_953_421_312.25, "2^49 and a quarter counts as 2^49");
    kani::cover!(r == -562_949_953_421_312.5, "minus 2^49 and a half counts as the whole number away from 0");
    kani::cover!(r == TWO_52 - 0.5, "the last half counts as 2^52");
}
