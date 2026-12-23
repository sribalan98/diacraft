//! Kani harnesses of a box held to a guide point: [`point_holds`], for any finite box, point and shift on both
//! axes, and for the box edges, shifts and points of a grid on one. Each harness says its law; what is not proved is the last section of this file.

use super::{Anchor, Axis, Edges, ON_POINT, Rect, Subject, point_holds};

/// Box edges, shifts and guide points on a grid, along one axis. With the edges 0 and 2 and no shift, the box is on the point 1 by its middle, on 0 by its low
/// edge and on 2 by its high edge; the high edge 2.000001 and the shift 1e-6 put it about [`ON_POINT`] off them.
const LOWS: [f64; 4] = [-1.0, 0.0, 1.0e-7, 2.0];
const HIGHS: [f64; 4] = [0.0, 2.0, 2.000_001, 4.0];
const SHIFTS: [f64; 4] = [0.0, 0.5, -1.0, 1.0e-6];
const POINTS: [f64; 4] = [0.0, 1.0, 2.0, 2.5];

fn any_finite() -> f64 {
    let v: f64 = kani::any();
    kani::assume(v.is_finite());
    v
}

/// One of four numbers, picked by the checker.
fn one_of(values: [f64; 4]) -> f64 {
    let i: usize = kani::any();
    kani::assume(i < values.len());
    values[i]
}

/// Whether `v`, shifted by `shift`, is within [`ON_POINT`] of `line`.
fn on(v: f64, shift: f64, line: f64) -> bool {
    (v + shift - line).abs() <= ON_POINT
}

/// The part of the span from `low` to `high` that lies on `line` after the shift, the middle before the low end and the low end before the high one.
fn part_on(low: f64, high: f64, shift: f64, line: f64) -> Option<Anchor> {
    if on((low + high) / 2.0, shift, line) {
        Some(Anchor::Middle)
    } else if on(low, shift, line) {
        Some(Anchor::Low)
    } else if on(high, shift, line) {
        Some(Anchor::High)
    } else {
        None
    }
}

/// The law of the two holds of the box `r` shifted by `moved` onto the guide point `at`, checked on what [`point_holds`] gives, which is returned.
fn holds_as_the_law_says(guide: u32, r: Rect, at: (f64, f64), moved: (f64, f64)) -> [Option<Anchor>; 2] {
    let holds = point_holds(guide, at, &Subject::Box(r), moved);
    match (part_on(r.x0, r.x1, moved.0, at.0), part_on(r.y0, r.y1, moved.1, at.1)) {
        (Some(x), Some(y)) => {
            assert!(holds[0].is_some_and(|h| h.guide == guide && h.axis == Axis::X && h.line.to_bits() == at.0.to_bits() && h.anchor == x));
            assert!(holds[1].is_some_and(|h| h.guide == guide && h.axis == Axis::Y && h.line.to_bits() == at.1.to_bits() && h.anchor == y));
        }
        _ => {
            assert!(holds[0].is_none() && holds[1].is_none());
        }
    }
    holds.map(|h| h.map(|h| h.anchor))
}

/// A box on a guide point is held on both axes or on neither, by that guide, along x and then y, each at the point's coordinate.
#[kani::proof]
#[kani::unwind(4)]
fn a_box_on_a_guide_point_is_held_by_the_guide_on_both_axes_or_not_at_all() {
    let r = Rect { x0: any_finite(), y0: any_finite(), x1: any_finite(), y1: any_finite() };
    let (at, moved) = ((any_finite(), any_finite()), (any_finite(), any_finite()));
    let guide: u32 = kani::any();
    let holds = point_holds(guide, at, &Subject::Box(r), moved);
    assert!(holds[0].is_some() == holds[1].is_some());
    assert!(holds[0].is_none_or(|h| h.guide == guide && h.axis == Axis::X && h.line.to_bits() == at.0.to_bits()));
    assert!(holds[1].is_none_or(|h| h.guide == guide && h.axis == Axis::Y && h.line.to_bits() == at.1.to_bits()));
    kani::cover!(holds[0].is_some(), "a box held");
    kani::cover!(holds[0].is_none(), "a box not on the point");
}

/// Along x, on the grid, with the box's y put on the point by its middle.
#[kani::proof]
#[kani::unwind(4)]
fn the_x_hold_names_the_part_on_the_point_on_a_grid() {
    let r = Rect { x0: one_of(LOWS), y0: 1.0, x1: one_of(HIGHS), y1: 3.0 };
    let (at, moved) = ((one_of(POINTS), 2.5), (one_of(SHIFTS), 0.5));
    let held = holds_as_the_law_says(kani::any(), r, at, moved)[0];
    kani::cover!(held == Some(Anchor::Middle), "a box held by its middle");
    kani::cover!(held == Some(Anchor::Low), "a box held by its left edge");
    kani::cover!(held == Some(Anchor::High), "a box held by its right edge");
    kani::cover!(held.is_none(), "a box not on the point");
}

/// Along y, on the grid, with the box's x put on the point by its low edge.
#[kani::proof]
#[kani::unwind(4)]
fn the_y_hold_names_the_part_on_the_point_on_a_grid() {
    let r = Rect { x0: -1.0, y0: one_of(LOWS), x1: 3.0, y1: one_of(HIGHS) };
    let (at, moved) = ((-2.0, one_of(POINTS)), (-1.0, one_of(SHIFTS)));
    let held = holds_as_the_law_says(kani::any(), r, at, moved)[1];
    kani::cover!(held == Some(Anchor::Middle), "a box held by its middle");
    kani::cover!(held == Some(Anchor::Low), "a box held by its bottom edge");
    kani::cover!(held == Some(Anchor::High), "a box held by its top edge");
    kani::cover!(held.is_none(), "a box not on the point");
}

/// A place (a drawing tool's point, a connector's end) and a box being resized are held to no guide point.
#[kani::proof]
#[kani::unwind(4)]
fn only_a_box_is_held_to_a_guide_point() {
    let r = Rect { x0: kani::any(), y0: kani::any(), x1: kani::any(), y1: kani::any() };
    let edges = Edges { left: kani::any(), bottom: kani::any(), right: kani::any(), top: kani::any() };
    let subject = if kani::any() { Subject::Point((kani::any(), kani::any())) } else { Subject::Edges(r, edges) };
    let holds = point_holds(kani::any(), (kani::any(), kani::any()), &subject, (kani::any(), kani::any()));
    assert!(holds[0].is_none() && holds[1].is_none());
}

// --- Not proved here ---

// **Not proved here:** the part a hold names for any finite box, point and shift. With every number free, the law ran past 600 seconds (the checker
// matches the sums of the law against those of the function as circuits), on both axes and on one; the grid takes its place.
