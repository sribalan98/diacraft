//! Kani harnesses of where the middle leg of a Z crosses: the end [`zleg_end`] picks from the two boxes, and [`crossing`], the
//! place of the leg between the two ends. Each harness says its law.

use super::{Axis, Quad, Turn, ZLEG_BAND_HIGH, ZLEG_BAND_LOW, ZLEG_TOLERANCE, ZlegEnd, crossing, zleg_end};

/// Half the largest number: two ends no further out than this add up to a number.
const REACH: f64 = f64::MAX / 2.0;

fn any_axis() -> Axis {
    if kani::any() { Axis::X } else { Axis::Y }
}

/// A box of any four corners: NaN, the infinities and both zeros included.
fn any_quad() -> Quad {
    kani::any()
}

/// The coordinates of a box's four corners along `axis`.
fn along(quad: &Quad, axis: Axis) -> [f64; 4] {
    match axis {
        Axis::X => [quad[0].0, quad[1].0, quad[2].0, quad[3].0],
        Axis::Y => [quad[0].1, quad[1].1, quad[2].1, quad[3].1],
    }
}

/// The least and the most of four coordinates, or `None` when one of them is not a finite number.
fn span(v: [f64; 4]) -> Option<(f64, f64)> {
    let finite = v[0].is_finite() & v[1].is_finite() & v[2].is_finite() & v[3].is_finite();
    finite.then(|| (v[0].min(v[1]).min(v[2]).min(v[3]), v[0].max(v[1]).max(v[2]).max(v[3])))
}

/// A turn of any distance (NaN, the infinities and the numbers not above 0 included) out of either end, or none.
fn any_turn() -> Option<Turn> {
    if kani::any() { Some(Turn { distance: kani::any(), near: if kani::any() { ZlegEnd::Begin } else { ZlegEnd::End } }) } else { None }
}

/// The gap between the boxes along the axis is the most of their least coordinates less the least of their most ones, and the leg turns near the end
/// exactly when that gap is above the band's low bound and at most its high bound (each with the tolerance); a box with a corner of no number on the axis picks the begin.
/// For any two boxes, NaN and the infinities included, seen along either axis; a corner of no number across the axis plays no part.
#[kani::proof]
#[kani::unwind(5)]
fn the_leg_turns_near_the_end_exactly_when_the_gap_is_in_the_band() {
    let (begin, end, axis) = (any_quad(), any_quad(), any_axis());
    let picked = zleg_end(&begin, &end, axis);
    let gap = match (span(along(&begin, axis)), span(along(&end, axis))) {
        (Some(a), Some(b)) => Some(a.0.max(b.0) - a.1.min(b.1)),
        _ => None,
    };
    let in_band = gap.is_some_and(|g| g > ZLEG_BAND_LOW + ZLEG_TOLERANCE && g <= ZLEG_BAND_HIGH + ZLEG_TOLERANCE);
    assert!((picked == ZlegEnd::End) == in_band);
    kani::cover!(picked == ZlegEnd::End, "boxes whose gap is in the band turn the leg near the end");
    kani::cover!(gap.is_some_and(|g| g > ZLEG_BAND_HIGH + ZLEG_TOLERANCE), "boxes further apart turn it near the begin");
    kani::cover!(gap.is_some_and(|g| g <= ZLEG_BAND_LOW + ZLEG_TOLERANCE), "boxes that overlap more turn it near the begin");
    kani::cover!((picked == ZlegEnd::End) & (axis == Axis::X) & begin[0].1.is_nan(), "a corner of no number across the axis plays no part");
}

/// The end picked does not depend on which box is the begin's.
#[kani::proof]
#[kani::unwind(5)]
fn the_end_picked_is_the_same_with_the_boxes_swapped() {
    let (a, b, axis) = (any_quad(), any_quad(), any_axis());
    let picked = zleg_end(&a, &b, axis);
    assert!(picked == zleg_end(&b, &a, axis));
    kani::cover!(picked == ZlegEnd::End, "a pair of boxes that turns the leg near the end");
    kani::cover!(picked == ZlegEnd::Begin, "a pair of boxes that turns it near the begin");
}

/// A corner of either box whose coordinate along the axis is no finite number picks the begin, whatever the other corners are.
#[kani::proof]
#[kani::unwind(5)]
fn a_corner_of_no_number_on_the_axis_picks_the_begin() {
    let (mut begin, mut end, axis) = (any_quad(), any_quad(), any_axis());
    let bad: f64 = kani::any();
    kani::assume(!bad.is_finite());
    let corner: usize = kani::any();
    kani::assume(corner < 4);
    let on_end: bool = kani::any();
    let quad = if on_end { &mut end } else { &mut begin };
    match axis {
        Axis::X => quad[corner].0 = bad,
        Axis::Y => quad[corner].1 = bad,
    }
    assert!(zleg_end(&begin, &end, axis) == ZlegEnd::Begin);
    kani::cover!(bad.is_nan() & on_end, "a corner of no number on the end's box");
    kani::cover!(bad.is_infinite() & !on_end, "an infinite corner on the begin's box");
}

/// The crossing lies between the two ends, for ends no further out than [`REACH`] and any turn or none: half way, or a turn's distance out of one end toward the other.
#[kani::proof]
fn the_crossing_lies_between_the_ends() {
    let (from, to): (f64, f64) = (kani::any(), kani::any());
    kani::assume(from.abs() <= REACH && to.abs() <= REACH);
    let turn = any_turn();
    let at = crossing(from, to, turn);
    assert!(at >= from.min(to) && at <= from.max(to));
    let middle = (from + to) / 2.0;
    kani::cover!(turn.is_some_and(|t| t.near == ZlegEnd::Begin) & (at != middle), "a turn near the begin moves the leg");
    kani::cover!(turn.is_some_and(|t| t.near == ZlegEnd::End) & (at != middle), "a turn near the end moves the leg");
    kani::cover!((from.abs() == REACH) & (to.abs() == REACH) & (from != to), "the ends as far out as they may be");
}

/// The crossing lies between any two finite ends, with any turn or none.
/// Two ends that add up to more than the largest number, or of two signs that differ by more, are crossed half way with each end halved first, never
/// at an infinity.
#[kani::proof]
fn the_crossing_lies_between_any_two_finite_ends() {
    let (from, to): (f64, f64) = (kani::any(), kani::any());
    kani::assume(from.is_finite() && to.is_finite());
    let at = crossing(from, to, any_turn());
    assert!(at >= from.min(to) && at <= from.max(to));
}

/// No turn, or a turn whose distance is not above 0 or is more than half the way between the ends, gives half way, `(from + to) / 2.0` bit for bit, for any finite
/// ends where that is a number (where it is not, `the_crossing_lies_between_any_two_finite_ends` holds).
#[kani::proof]
fn the_crossing_is_half_way_without_a_turn_that_fits() {
    let (from, to): (f64, f64) = (kani::any(), kani::any());
    kani::assume(from.is_finite() && to.is_finite());
    let turn = any_turn();
    kani::assume(!turn.is_some_and(|t| t.distance > 0.0 && (to - from).abs() / 2.0 >= t.distance));
    let half = (from + to) / 2.0;
    assert!(!half.is_finite() || crossing(from, to, turn).to_bits() == half.to_bits());
    kani::cover!(turn.is_some_and(|t| t.distance.is_nan()), "a turn of no number");
    kani::cover!(turn.is_some_and(|t| t.distance > 0.0), "a turn further than half way");
}

/// A turn that fits moves the leg its distance out of the end it names: between 0 and 10, a turn of 1 crosses 1 out of that end. The covers show that a turn
/// near the begin is picked, and moves the leg, for some ends and distance.
#[kani::proof]
fn a_turn_that_fits_moves_the_leg_out_of_the_end_it_names() {
    let near = if kani::any() { ZlegEnd::Begin } else { ZlegEnd::End };
    let (from, to): (f64, f64) = if kani::any() { (0.0, 10.0) } else { (10.0, 0.0) };
    let turn = Some(Turn { distance: 1.0, near });
    assert!(turn.is_some_and(|t| t.near == near));
    let out_of = if near == ZlegEnd::Begin { from } else { to };
    assert!((crossing(from, to, turn) - out_of).abs() == 1.0);
    kani::cover!(near == ZlegEnd::Begin, "a turn near the begin");
    kani::cover!(near == ZlegEnd::End, "a turn near the end");
    kani::cover!(matches!(any_turn(), Some(Turn { near: ZlegEnd::Begin, .. })), "any turn, near the begin");
    let (a, b, d): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(a.is_finite() && b.is_finite() && d.is_finite());
    let at = crossing(a, b, Some(Turn { distance: d, near: ZlegEnd::Begin }));
    kani::cover!(at.is_finite() & (at != (a + b) / 2.0), "any ends, and a turn near the begin that moves the leg");
}
