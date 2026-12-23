//! Kani harnesses of the band of a list of phases ([`band_of`]) and of a structure seen in a mirror (
//! [`Screen::mirrored`], [`mirrored_side`]). The band's harnesses hold for any held number or none, at each of the eight scales in [`KS`], or for any
//! `k` as each says; what is not proved is the last section of this file.

use super::{EPS, PHASE_BAND_INCHES, Screen, band_of, mirrored_side};
use crate::stencil::container::Side;

/// The most drawing units to a paper inch for which four inches of paper are a number: a quarter of the largest number.
const MOST_K: f64 = f64::MAX / 4.0;

/// Drawing units to a paper inch at which the band is checked: a trillionth (the tolerance [`EPS`] is then more than a tenth of an inch), a foot, an inch, a
/// centimetre, a millimetre, a pixel, a million and [`MOST_K`].
const KS: [f64; 8] = [1.0e-12, 1.0 / 12.0, 1.0, 2.54, 25.4, 96.0, 1.0e6, MOST_K];

/// The sides a heading can lie along, in a list to pick from.
const SIDES: [Side; 4] = [Side::Left, Side::Right, Side::Top, Side::Bottom];

/// A held length from 0.1 to 4 inches of paper (each within [`EPS`]) is the band; any other number, or none, gives the usual 0.35 inch; at each
/// of [`KS`].
#[kani::proof]
#[kani::unwind(9)]
fn a_held_band_from_a_tenth_to_four_inches_is_kept_and_any_other_is_the_usual_one_at_eight_scales() {
    let held: Option<f64> = kani::any();
    let (mut kept, mut thin, mut thick) = (false, false, false);
    let mut i = 0;
    while i < KS.len() {
        let k = KS[i];
        let band = band_of(held, k);
        match held {
            Some(b) if b >= 0.1 * k - EPS && b <= 4.0 * k + EPS => {
                assert!(band.to_bits() == b.to_bits());
            }
            _ => {
                assert!(band.to_bits() == (0.35 * k).to_bits());
            }
        }
        kept |= held.is_some_and(|b| band == b);
        thin |= held.is_some_and(|b| b < 0.1 * k - EPS);
        thick |= held.is_some_and(|b| b > 4.0 * k + EPS);
        i += 1;
    }
    kani::cover!(kept, "a held band kept");
    kani::cover!(thin, "a held band too thin");
    kani::cover!(thick, "a held band too thick");
    kani::cover!(held.is_some_and(f64::is_nan), "a held number that is no number");
}

/// A held number that is not finite gives the usual band, at each of [`KS`].
#[kani::proof]
#[kani::unwind(9)]
fn a_held_number_that_is_not_finite_gives_the_usual_band_at_eight_scales() {
    let held: f64 = kani::any();
    kani::assume(!held.is_finite());
    let mut i = 0;
    while i < KS.len() {
        assert!(band_of(Some(held), KS[i]).to_bits() == (PHASE_BAND_INCHES * KS[i]).to_bits());
        i += 1;
    }
    kani::cover!(held == f64::INFINITY, "a held infinity");
    kani::cover!(held.is_nan(), "a held number that is no number");
}

/// The band is a finite number from a tenth of an inch to four inches of paper (each within [`EPS`]), at each of [`KS`].
#[kani::proof]
#[kani::unwind(9)]
fn the_band_is_a_number_from_a_tenth_to_four_inches_at_eight_scales() {
    let held: Option<f64> = kani::any();
    let mut nothing = false;
    let mut i = 0;
    while i < KS.len() {
        let (k, band) = (KS[i], band_of(held, KS[i]));
        assert!(band.is_finite() && band >= 0.1 * k - EPS && band <= 4.0 * k + EPS);
        nothing |= band <= 0.0;
        i += 1;
    }
    kani::cover!(nothing, "a k so small that the tolerance takes a band of no thickness");
}

/// Drawing units to a paper inch: any finite number above 0.
fn any_k() -> f64 {
    let k: f64 = kani::any();
    kani::assume(k.is_finite() && k > 0.0);
    k
}

/// A held number that is not finite gives the usual band, for any power of two `k` from 2^-1022 to 2^1023 (from 2^1022 on, four inches of paper are an
/// infinity of drawing units). For any finite `k` the same law ran past 600 s: the checker compares two products by a free `k` as circuits. For any
/// finite `k`, `the_band_is_a_number_for_any_k` shows that a held number that is not finite is never the band.
#[kani::proof]
fn a_held_number_that_is_not_finite_gives_the_usual_band_for_any_power_of_two_k() {
    let held: f64 = kani::any();
    kani::assume(!held.is_finite());
    let exponent: u64 = kani::any();
    kani::assume((1..=2046).contains(&exponent));
    let k = f64::from_bits(exponent << 52);
    assert!(band_of(Some(held), k).to_bits() == (PHASE_BAND_INCHES * k).to_bits());
    kani::cover!(4.0 * k == f64::INFINITY, "a k past which four inches of paper are no number");
}

/// The band is a finite number, for any finite `k` above 0.
#[kani::proof]
fn the_band_is_a_number_for_any_k() {
    let (held, k): (Option<f64>, f64) = (kani::any(), any_k());
    assert!(band_of(held, k).is_finite());
}

fn any_screen() -> Screen {
    Screen { l: kani::any(), t: kani::any(), r: kani::any(), b: kani::any() }
}

/// Whether two boxes are the same bit for bit (`-0.0` is not `0.0`, and a NaN is the same as itself).
fn same(a: Screen, b: Screen) -> bool {
    a.l.to_bits() == b.l.to_bits() && a.t.to_bits() == b.t.to_bits() && a.r.to_bits() == b.r.to_bits() && a.b.to_bits() == b.b.to_bits()
}

/// Right to Left applied twice is Left to Right, bit for bit, for every box: a mirror only swaps the sides and changes their signs.
#[kani::proof]
fn a_box_mirrored_twice_is_the_box() {
    let s = any_screen();
    assert!(same(s.mirrored().mirrored(), s));
    kani::cover!(!same(s.mirrored(), s), "a mirror moves a box");
    kani::cover!(s.l.is_nan() & s.r.is_infinite(), "a box with a side of no number and an infinite one comes back too");
}

/// A mirrored box keeps its top and bottom bit for bit, and its left side stays at or left of its right side.
#[kani::proof]
fn a_mirrored_box_keeps_its_top_its_bottom_and_its_order() {
    let s = any_screen();
    let m = s.mirrored();
    assert!(m.t.to_bits() == s.t.to_bits() && m.b.to_bits() == s.b.to_bits());
    assert!(!(s.l <= s.r) || m.l <= m.r);
    kani::cover!((s.l < s.r) & (m.l < m.r), "a box of some width");
}

/// A mirrored box is as wide as the box (the same number, or no number for both).
#[kani::proof]
fn a_mirrored_box_keeps_its_width() {
    let s = any_screen();
    // Infinities of one sign on both sides would make a width of no number: they are no box.
    kani::assume(!(s.l.is_infinite() && s.l == s.r));
    let (was, is) = (s.width(), s.mirrored().width());
    assert!(was.to_bits() == is.to_bits() || (was.is_nan() && is.is_nan()));
    kani::cover!(was > 0.0, "a box of some width");
}

/// A heading's side mirrored twice is its side; left and right change places, and the top and the bottom stay.
#[kani::proof]
fn a_side_mirrored_twice_is_the_side_and_only_left_and_right_change_places() {
    let i: usize = kani::any();
    kani::assume(i < SIDES.len());
    let side = SIDES[i];
    let m = mirrored_side(side);
    assert!(mirrored_side(m) == side);
    let expected = match side {
        Side::Left => Side::Right,
        Side::Right => Side::Left,
        Side::Top | Side::Bottom => side,
    };
    assert!(m == expected);
}

// --- Not proved here ---

// **Not proved here:** that a held band within the limits is kept, that the band is within them, and that a held number that is not finite gives
// exactly the usual band, for any finite `k` above 0. With `k` a free number, each ran past 600 seconds (the checker works through the products by
// `k` as circuits); the scales are fixed numbers or powers of two instead.
