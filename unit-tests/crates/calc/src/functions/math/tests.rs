use super::*;
use std::f64::consts::TAU;

/// A stream of bit patterns, for numbers of every size.
fn bits(seed: u64) -> impl FnMut() -> u64 {
    let mut s = seed;
    move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    }
}

/// A finite angle of any size, from the smallest subnormal to the largest number, lands from 0 up to but not including a turn. A reduction by
/// `x - turn * floor(x / turn)` leaves the range at sizes where its product rounds (`-9.3E-10` for `-6691341.02`, `-2.3E18` for `2E34`), and
/// `rem_euclid` alone gives a whole turn for a hair below 0.
#[test]
fn wrap_turn_lands_in_a_turn_for_every_finite_angle() {
    let mut next = bits(0x9e37_79b9_7f4a_7c15);
    let mut seen_small_negative = false;
    for _ in 0..400_000 {
        let x = f64::from_bits(next());
        if !x.is_finite() {
            continue;
        }
        let r = wrap_turn(x);
        assert!((0.0..TAU).contains(&r), "wrap_turn({x:e}) = {r:e}");
        assert!(!r.is_sign_negative(), "wrap_turn({x:e}) is a negative zero");
        seen_small_negative |= x < 0.0 && x > -1e-10;
    }
    assert!(seen_small_negative, "the sweep reaches the hair below zero");
    // The edges, by name.
    let hair = [f64::MIN_POSITIVE, 5e-324, 1e-20, 1e-17, 1e-16, 4.4e-16, 5.0e-16, 1e-15, 1e-10, 1.0];
    let multiples = [1.0, 2.0, 3.0, 4.0, 1e3, 1e6, 1e10].map(|k| k * TAU);
    for base in hair.iter().copied().chain(multiples) {
        for x in [base, -base, base.next_up(), -base.next_up(), base.next_down(), -base.next_down()] {
            let r = wrap_turn(x);
            assert!((0.0..TAU).contains(&r), "wrap_turn({x:e}) = {r:e}");
        }
    }
    for x in [f64::MAX, f64::MIN, -0.0, 0.0, TAU, -TAU, TAU.next_down(), -TAU.next_down(), TAU.next_up(), -TAU.next_up()] {
        let r = wrap_turn(x);
        assert!((0.0..TAU).contains(&r), "wrap_turn({x:e}) = {r:e}");
    }
}

/// The angle is the same angle: for sizes where `f64` still has room for a turn's worth of digits, the result differs from the angle by a
/// whole number of turns, to the precision of the angle.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's number is below 20,000,000")]
fn wrap_turn_keeps_the_angle() {
    let mut next = bits(0x2545_f491_4f6c_dd1d);
    for _ in 0..100_000 {
        let x = ((next() % 20_000_000) as f64 - 10_000_000.0) / 1_000.0;
        let r = wrap_turn(x);
        let turns = (x - r) / TAU;
        assert!((turns - turns.round()).abs() < 1e-9, "wrap_turn({x}) = {r}: {turns} turns");
    }
    assert_eq!(wrap_turn(1.0), 1.0);
    assert_eq!(wrap_turn(-1.0), TAU - 1.0);
    assert_eq!(wrap_turn(TAU), 0.0);
    assert_eq!(wrap_turn(-TAU), 0.0);
}

/// A number that is not finite has no turn: NaN, which `BOUND` answers as 0 as before and `GRAVITY` takes as no angle between its limits.
#[test]
fn wrap_turn_has_no_answer_for_what_is_not_finite() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(wrap_turn(x).is_nan());
    }
}

/// `BOUND`'s sweep ends on a range that holds NaN, which is equal to no range, itself included, and so a group of its own. A sweep that compared a
/// group's first range with itself would never move on, and this test would not end (nextest would stop it). No file brings NaN to
/// `BOUND` today (the Kani harnesses of `functions/math/kani_k12.rs` prove that the sweep ends for any numbers).
#[test]
fn bound_ends_on_a_range_that_holds_nan() {
    assert_eq!(nested_flags(&[(f64::NAN, 1.0)]), vec![false]);
    assert_eq!(nested_flags(&[(0.0, 2.0), (f64::NAN, 2.0), (0.0, f64::NAN)]).len(), 3);
    // A value inside `0..2` goes to its closer end, the range that holds NaN left out.
    assert_eq!(bound_exclusive(1.0, &[(f64::NAN, 2.0), (0.0, 2.0)]), 2.0);
    assert_eq!(bound_exclusive(0.5, &[(f64::NAN, 2.0), (0.0, 2.0)]), 0.0);
}

/// A range from a negative zero is inside one from zero that holds it, as the same range from zero is; and a range that ends at minus
/// infinity is inside nothing when no range holds it. A sweep that sorts -0 ahead of 0 has not seen the holder yet, with its largest
/// end at minus infinity (the formula's side is `integration-tests/crates/calc/it/functions/math.rs`).
#[test]
fn bound_sweep_reads_a_negative_zero_as_zero_and_holds_nothing_inside_no_range() {
    assert_eq!(nested_flags(&[(-0.0, 1.0), (0.0, 2.0)]), vec![true, false]);
    assert_eq!(nested_flags(&[(0.0, 1.0), (0.0, 2.0)]), vec![true, false]);
    assert_eq!(nested_flags(&[(-0.0, 1.0), (0.0, 1.0)]), vec![false, false]);
    assert_eq!(nested_flags(&[(f64::NEG_INFINITY, f64::NEG_INFINITY)]), vec![false]);
    assert_eq!(nested_flags(&[(f64::NEG_INFINITY, f64::NEG_INFINITY), (f64::NEG_INFINITY, 5.0)]), vec![true, false]);
}
