//! Kani harnesses of the arithmetic of Rotate Diagram and Flip Diagram: whether two shapes turned about each other ([`turned_about`]), and
//! what four quarter turns do to a link between two boxes; the four ways a vector goes are proved in
//! `way/kani_proofs.rs`. `f64::hypot` is a function of the C library, which Kani does not model: [`any_length_of`] stands in, with any length within
//! bounds every C library keeps, so what is proved holds for the real one. Each harness says its law; the limit of the rule as read and what is not
//! proved are the last section of this file.

use super::{P, Way, link_after, moved_to_axis, turned_about};

/// One harness for each pair of box sizes, so that each solves alone.
macro_rules! with_boxes {
    ($check:ident, $name:ident, $first:expr, $second:expr) => {
        #[kani::proof]
        fn $name() {
            $check($first, $second);
        }
    };
}

// Four quarter turns of `link_after` give back the offset of any link whose boxes are apart along it, diagonal links included,
// where each coordinate of the offset is one on which the boxes are apart or touch, or is less than the smaller of the two half-size sums. Each
// axis's gap goes to the other axis and back, and an offset where the boxes overlap is kept as it is. A turn that read
// the link along the axis on which the boxes are further apart, and kept the offset across it as a distance between middles, would bring two 2 by 1
// boxes whose middles are 8.25 apart across the page and 7.9375 down it back 10.25 across and 9.9375 down.
with_boxes!(any_link_comes_back, four_right_turns_bring_back_any_link_between_two_boxes_of_2_by_1, (2.0, 1.0), (2.0, 1.0));
with_boxes!(any_link_comes_back, four_right_turns_bring_back_any_link_between_boxes_of_2_by_1_and_1_by_1, (2.0, 1.0), (1.0, 1.0));

/// The most a coordinate is in the harnesses of `turned_about`, so that the products and sums it makes of two of them are finite. Past it, `0 × ∞` and `∞ − ∞` make a
/// NaN inside `turned_about`, which Kani's NaN check reports though the function reads it as no way (`lengths.is_nan()`, and every comparison with a NaN is false).
const LARGE: f64 = 1.0e150;

/// The most a coordinate of the offset between the middles of a link's two shapes is in these harnesses, in drawing units.
const FAR: f64 = 1000.0;

/// A vector of any two numbers: NaN, the infinities and both zeros included.
pub(super) fn any_vector() -> P {
    (kani::any(), kani::any())
}

/// `f64::hypot` as these harnesses take it: +inf when either coordinate is infinite (a NaN beside it included), NaN when either is NaN, and otherwise any number from half
/// the larger coordinate's size to one and a half times it. The length of a vector lies between that size and √2 times it, and a C library is within an ulp or two of it,
/// so the real `hypot` is always one of these (the half leaves room below the smallest subnormals; one and a half times a size past the largest number is +inf, as the
/// length may be).
fn any_length_of(x: f64, y: f64) -> f64 {
    if x.is_infinite() || y.is_infinite() {
        return f64::INFINITY;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    let most = x.abs().max(y.abs());
    let length: f64 = kani::any();
    kani::assume(length >= 0.5 * most && length <= 1.5 * most);
    length
}

/// A vector whose coordinates are each a NaN or a number of size at most [`LARGE`].
fn any_way() -> P {
    let v = any_vector();
    kani::assume((v.0.is_nan() || v.0.abs() <= LARGE) && (v.1.is_nan() || v.1.abs() <= LARGE));
    v
}

/// Two shapes that lie on one another (a way of no length: both coordinates zero, of either sign), or a way with a coordinate that is no number, have not turned about
/// each other, whatever the other way is. This holds whatever length `hypot` gives.
#[kani::proof]
#[kani::stub(f64::hypot, any_length_of)]
fn a_way_of_no_length_or_of_no_number_has_not_turned() {
    let (was, is) = (any_way(), any_way());
    let nothing = |v: P| v.0 == 0.0 && v.1 == 0.0;
    let no_number = |v: P| v.0.is_nan() || v.1.is_nan();
    kani::assume(nothing(was) || nothing(is) || no_number(was) || no_number(is));
    assert!(!turned_about(was, is));
    kani::cover!(nothing(was) & (is.0.abs() > 1.0e100), "no way, and a very long one");
    kani::cover!(nothing(is) & !nothing(was) & !no_number(was), "a way that became none");
    kani::cover!(no_number(is) & !no_number(was) & !nothing(was), "a way that became no number");
}

/// A way and the opposite way have turned about each other (a half turn), for any way of numbers at least a ten-thousandth of a unit long along one axis, so that the
/// product of the two lengths is past `TOUCH`, and at most [`LARGE`].
#[kani::proof]
#[kani::stub(f64::hypot, any_length_of)]
fn a_way_and_its_opposite_have_turned() {
    let v = any_way();
    kani::assume(!v.0.is_nan() && !v.1.is_nan() && v.0.abs().max(v.1.abs()) >= 1.0e-4);
    assert!(turned_about(v, (-v.0, -v.1)));
    kani::cover!(v.0.abs() > 1.0e100, "a very long way");
    kani::cover!((v.0 == 0.0) & (v.1 < 0.0), "a way down the page");
}

/// An offset between the middles of two shapes, each coordinate at most [`FAR`] (so no NaN).
fn any_offset() -> P {
    let offset = any_vector();
    kani::assume(offset.0.abs() <= FAR && offset.1.abs() <= FAR);
    offset
}

/// Half the sum of the sizes of the two boxes along each axis, as `link_after` takes them.
fn halves(first: P, second: P) -> P {
    ((first.0 + second.0) / 2.0, (first.1 + second.1) / 2.0)
}

/// The gap between the edges of the two boxes along the axis their link runs on (the axis on which they are furthest apart, x on a tie), and how far apart their middles
/// are across it.
fn gap_and_across(offset: P, half: P) -> (f64, f64) {
    let (x, y) = (offset.0.abs() - half.0, offset.1.abs() - half.1);
    if x >= y { (x, offset.1.abs()) } else { (y, offset.0.abs()) }
}

/// Whether `d` is `offset` to within a part in 10^9 of the offset's size, and 10^-9 of a unit near the origin.
pub(super) fn back(d: P, offset: P) -> bool {
    let room = 1.0e-9 * (1.0 + offset.0.abs() + offset.1.abs());
    (d.0 - offset.0).abs() <= room && (d.1 - offset.1).abs() <= room
}

/// The offset after four quarter turns right of the link between boxes of sizes `first` and `second`.
fn four_right(offset: P, first: P, second: P) -> P {
    let turn = |d: P| link_after(Way::Right, d, first, second);
    turn(turn(turn(turn(offset))))
}

/// Rotate Diagram applied four times is no turn, for any link whose boxes are apart along its axis, diagonal or straight, within the limit of the rule as read (a
/// coordinate where the boxes overlap is less than the smaller half-size sum). A turn that kept the offset across the link as a distance between middles fails it:
/// between two 2 by 1 boxes the offset (8.25, -7.9375) comes back as (10.25, -9.9375), and between a 2 by 1 box and a 1 by 1 box (-256, -255.749...) as
/// (-257, -256.749...).
fn any_link_comes_back(first: P, second: P) {
    let offset = any_offset();
    let half = halves(first, second);
    let (gap, across) = gap_and_across(offset, half);
    kani::assume(gap > 0.0);
    // Each coordinate is one on which the boxes are apart or touch, or less than the smaller half-size sum (the limit of the rule as read).
    let small = half.0.min(half.1);
    kani::assume((offset.0.abs() >= half.0 || offset.0.abs() < small) && (offset.1.abs() >= half.1 || offset.1.abs() < small));
    let d = four_right(offset, first, second);
    kani::cover!(across > half.0.max(half.1), "a diagonal link: the boxes are apart across it too");
    kani::cover!(across < half.0.min(half.1), "a straight link: the boxes overlap across it");
    kani::cover!(offset.1.abs() == half.1, "the boxes touch up and down the page");
    assert!(back(d, offset));
}

/// One coordinate of a link's offset, at most [`FAR`], moved from an axis where half the boxes' sizes add up to `from` to one where they add up to `to` and back, twice,
/// as four quarter turns move it: it comes back to within a part in 10^9 of its size, and 10^-9 of a unit near 0, where the boxes are apart or touch and where the
/// coordinate is less than the smaller sum (the limit of the rule as read).
fn a_coordinate_comes_back(from: f64, to: f64) {
    let v: f64 = kani::any();
    kani::assume(v.abs() <= FAR && (v.abs() >= from || v.abs() < from.min(to)));
    let there_and_back = |x: f64| moved_to_axis(moved_to_axis(x, from, to), to, from);
    let d = there_and_back(there_and_back(v));
    kani::cover!(v.abs() < from, "the boxes overlap on this axis");
    kani::cover!(v.abs() == from, "the boxes touch on this axis");
    kani::cover!(v.abs() > from, "the boxes are apart on this axis");
    assert!((d - v).abs() <= 1.0e-9 * (1.0 + v.abs()));
}

// What four quarter turns do to one coordinate of an offset, [`moved_to_axis`] there and back twice, for each pair of half sizes of those boxes. A
// turn moves each coordinate alone, and the sign only goes along, so these are the four-turn law one axis at a time. Boxes that touch count as apart:
// read as overlapping, a gap of a part in 2^52 of an inch above boxes whose half heights add up to 1 would be lost to rounding on the axis where the
// widths add up to 2, and read there as an offset of the middles of 2, so four turns would put the boxes 1 inch further out.
with_boxes!(a_coordinate_comes_back, a_coordinate_moved_to_the_other_axis_and_back_twice_comes_back_from_2_to_1, 2.0, 1.0);
with_boxes!(a_coordinate_comes_back, a_coordinate_moved_to_the_other_axis_and_back_twice_comes_back_from_1_to_2, 1.0, 2.0);
with_boxes!(a_coordinate_comes_back, a_coordinate_moved_to_the_other_axis_and_back_twice_comes_back_from_1_5_to_1, 1.5, 1.0);
with_boxes!(a_coordinate_comes_back, a_coordinate_moved_to_the_other_axis_and_back_twice_comes_back_from_1_to_1_5, 1.0, 1.5);

// --- Not proved here ---

// **The limit of the rule as read** (not a harness): a coordinate on which the boxes overlap but which is at least the other axis's half-size sum
// does not come back. Between two 2 by 1 boxes, (1.5, -5) comes back as (2.5, -5): after the first turn the 1.5 lies up and down, past the 1 half the
// heights add up to, and the next turns keep that gap of 0.5 (unit test `an_offset_across_a_link_is_kept_as_a_distance_between_the_middles`).
//
// **Not proved here:** that the same way twice, or a way and a positive multiple of it, have not turned: the cross product `x * y - y * x` is 0 only
// because a product does not depend on the order of its factors, which the solver must prove of two different multiplier circuits. Both ran past 600
// s, also with one coordinate from a list of four numbers.
