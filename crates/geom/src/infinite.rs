//! The unbounded line of an `InfiniteLine` row.

use kurbo::{Affine, Line, Point, Rect};

/// An unbounded straight line through two points. A renderer cannot draw it, and no source says what bounds it; the project rule is to
/// clip it to what is being drawn ([`InfiniteLine::clip`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfiniteLine {
    pub p0: Point,
    pub p1: Point,
}

/// Where along the direction from the origin the line meets the window: how far, and the edge it is on (the edge is on x if `true`, and its place).
#[derive(Clone, Copy)]
struct Reach {
    at: f64,
    edge: Option<(bool, f64)>,
}

impl InfiniteLine {
    /// The same line after a transform (the shape's frame to the page, say): a line stays a line, so the two points carry it.
    pub fn transform(self, affine: Affine) -> InfiniteLine {
        InfiniteLine { p0: affine * self.p0, p1: affine * self.p1 }
    }

    /// The part of the line inside `rect`, or `None` if it misses it. Two equal points make no line, and points or a window that are not finite numbers give
    /// `None`. Two distinct finite points make a line, whatever the size of their difference or of the window's size over it: a line is not lost to a number that does
    /// not fit. Two limits remain, both in rounding and neither in a size. A line that crosses the window by less than about 1E-10 of the largest of the numbers given may be missed:
    /// the numbers place it to 1E-16 of that largest number, so a chord that short is lost in them. And where the difference of two coordinates passes
    /// the largest number, the direction is its half, and half of an odd number of the smallest numbers (5E-324) is rounded to an even one, so a line that leaves an axis by 3 of them
    /// is taken at 2 or 4, which can lose or widen a chord of any length (the old code gave no line at all where a difference passes the largest number).
    ///
    /// The ends are in the window and each is on one of its edges, exactly; they are on the line to within a rounding of the largest of the numbers given, and run from the
    /// side of `p0` to the side of `p1`. How it avoids a number that is too large:
    ///
    /// - The direction is the difference of the points, or half of it if the difference passes the largest number, and is then scaled by a power of two, which does not round,
    ///   so that its larger part is in [1, 2), or higher where that would turn the smaller part to a subnormal number or to 0 (a line leaves an axis by that little, and a window
    ///   off the axis is still crossed: `scaled_to_unit`). A distance over a step of at least 1 does not pass the largest number, and the smaller part's, which can, is then
    ///   infinite, far past anything the larger part reaches in the window, which orders it right.
    /// - How far along the direction an edge of the window is, from the point the line is worked from, is the difference of the two at full size where that is a number, divided
    ///   by the direction (`along`): a position of a few of the smallest numbers (5E-324 each) is not turned to 0 by a scale, which would lose the
    ///   line or cut it to a wrong segment. Only where the difference passes the largest number are the two taken at a quarter of their size, which
    ///   is when any of the numbers is over a quarter of the largest, so that no distance between two of them passes it. An end's other coordinate is
    ///   carried at that scale too, to within the rounding of a few of the smallest numbers.
    /// - The line is worked from whichever of the two points is nearer the window (the first when they are as near), so that a point in the window is on the answer whatever
    ///   the other is, and a far point gives only the direction. A window's edge is an end's own coordinate, and the other is carried along the direction from that point.
    pub fn clip(self, rect: Rect) -> Option<Line> {
        if !(self.p0.is_finite() && self.p1.is_finite() && rect.is_finite()) {
            return None;
        }
        if self.p0 == self.p1 {
            return None;
        }
        // (`abs` ignores a number that is not a number, so the window is tested before it.)
        let window = rect.abs();
        let (dx, dy) = way(self.p0, self.p1);
        let (step_x, step_y) = scaled_to_unit(dx, dy)?;
        let largest =
            [self.p0.x, self.p0.y, self.p1.x, self.p1.y, window.x0, window.y0, window.x1, window.y1].iter().fold(0.0f64, |most, n| most.max(n.abs()));
        let (down, up) = if largest > f64::MAX / 4.0 { (0.25, 4.0) } else { (1.0, 1.0) };
        let origin = nearer(self.p0, self.p1, window);
        // How far along the direction, from the origin, the line enters and leaves the window, and on which edge.
        let (mut from, mut to) = (Reach { at: f64::NEG_INFINITY, edge: None }, Reach { at: f64::INFINITY, edge: None });
        for (on_x, place, step, low, high) in [(true, origin.x, step_x, window.x0, window.x1), (false, origin.y, step_y, window.y0, window.y1)] {
            if step == 0.0 {
                if place < low || place > high {
                    return None;
                }
            } else {
                let (at_low, at_high) = (along(low, place, step, down), along(high, place, step, down));
                let (enter, leave) = if step > 0.0 { ((at_low, low), (at_high, high)) } else { ((at_high, high), (at_low, low)) };
                if enter.0 > from.at {
                    from = Reach { at: enter.0, edge: Some((on_x, enter.1)) };
                }
                if leave.0 < to.at {
                    to = Reach { at: leave.0, edge: Some((on_x, leave.1)) };
                }
            }
        }
        if from.at > to.at {
            return None;
        }
        // An end has one coordinate that is its edge's, exactly, and the other carried along the direction, and kept in the window against a last rounding.
        let end = |reach: Reach| {
            reach.edge.map(|(on_x, edge)| {
                if on_x {
                    Point::new(edge, ((origin.y * down + step_y * reach.at) * up).max(window.y0).min(window.y1))
                } else {
                    Point::new(((origin.x * down + step_x * reach.at) * up).max(window.x0).min(window.x1), edge)
                }
            })
        };
        let line = Line::new(end(from)?, end(to)?);
        (line.p0.is_finite() && line.p1.is_finite()).then_some(line)
    }
}

/// How far along the direction `step`, at the scale `down`, the edge `edge` is from the place `place`. The difference is taken at full size where it is a number, and then divided and
/// scaled: scaling the two numbers first would turn a subnormal one (a unit of 5E-324 is 0 at a quarter), and a line a few units from an edge of the window would be lost or cut where it
/// is not. Where the quotient passes the largest number at full size it is taken from the scaled difference, which is not small there (a step is not under 2^-1074, so the
/// difference is over 2^-50), so that no unit is lost; the smaller part of a direction can pass the largest number at full size and not at the scale, and the larger part's
/// distances are up to half of it at the scale, so that an infinite one would be put after them wrongly. Only where the difference itself passes the largest number
/// is it taken from the numbers at the scale (`down` is a quarter there, and the difference of two numbers at a quarter of their size is a number), as the pair is then of a size where a unit does not matter.
pub(crate) fn along(edge: f64, place: f64, step: f64, down: f64) -> f64 {
    let whole = edge - place;
    if !whole.is_finite() {
        return (edge * down - place * down) / step;
    }
    let far = whole / step;
    if far.is_finite() { far * down } else { whole * down / step }
}

/// The way from `a` to `b` as a pair of numbers: their difference, or half of it where the difference passes the largest number. A half of a coordinate is
/// exact, but for the last bit of a subnormal one, and the difference of two halves cannot pass the largest number. Only the way matters, not the length.
pub(crate) fn way(a: Point, b: Point) -> (f64, f64) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if dx.is_finite() && dy.is_finite() { (dx, dy) } else { (b.x * 0.5 - a.x * 0.5, b.y * 0.5 - a.y * 0.5) }
}

/// Whichever of the two points is nearer the window, the first if they are as near (the line is worked from it). How near is the largest distance along either axis, 0 only
/// inside the window (a difference of two numbers is 0 only if they are equal, subnormal ones too), and infinite if it passes the largest number, which still puts it after any point
/// that is nearer. `window` is in order (`Rect::abs`).
pub(crate) fn nearer(a: Point, b: Point, window: Rect) -> Point {
    let apart = |p: Point| (window.x0 - p.x).max(p.x - window.x1).max(window.y0 - p.y).max(p.y - window.y1).max(0.0);
    if apart(b) < apart(a) { b } else { a }
}

/// The pair of a [`way`] times a power of two that puts the larger of the two in [1, 2), or `None` if a power of two is not a number (it never is, for a way). A way is not zero and
/// not infinite: two distinct finite points differ by a number that is not 0 (a difference of two numbers is 0 only if they are equal, a subnormal one too), or the half of a
/// difference that passes the largest number, which is far from 0, and a half does not pass it. A power of two changes only the exponent, so the way is the same to the last bit.
/// That puts the smaller one under 2^-1022 (and to nothing, if it is under 2^-1075) when it is less than 2^-1022 of the larger, and a line that leaves an axis by that little would be
/// taken along it, and lost to a window off the axis it was on. So then the scale is raised to keep the smaller one a normal number, as far as the larger can go up to the largest
/// number: the larger is then over 1, which is all that a quotient by it not passing the largest number needs.
pub(crate) fn scaled_to_unit(x: f64, y: f64) -> Option<(f64, f64)> {
    let shift = unit_shift(x.abs().max(y.abs()), x.abs().min(y.abs()));
    // 2^1074 is past the largest number, so the power is applied in two steps of a size a number holds.
    let first = shift / 2;
    let (a, b) = (power_of_two(first)?, power_of_two(shift - first)?);
    Some((x * a * b, y * a * b))
}

/// The power of two that [`scaled_to_unit`] scales by, for the sizes of the larger and the smaller part (`larger` over 0, `smaller` from 0 to `larger`): the one that
/// puts `larger` in [1, 2), raised where it would put a `smaller` that is not 0 under 2^-1022, but no higher than puts `larger` under the largest number.
pub(crate) fn unit_shift(larger: f64, smaller: f64) -> i32 {
    let top = exponent(larger);
    let mut shift = -top;
    if smaller > 0.0 {
        shift = shift.max((-1022 - exponent(smaller)).min(1023 - top));
    }
    shift
}

/// The `e` for which 2^e <= `x` < 2^(e + 1), for a finite `x` over 0, a subnormal one too.
pub(crate) fn exponent(x: f64) -> i32 {
    let bits = x.to_bits();
    let field = ((bits >> 52) & 0x7ff) as i32;
    if field == 0 {
        // A subnormal number is its 52 fraction bits in units of 2^-1074.
        -1011 - (bits & ((1 << 52) - 1)).leading_zeros() as i32
    } else {
        field - 1023
    }
}

/// 2^`power` for the powers a normal number holds, and `None` for the others.
#[expect(clippy::cast_sign_loss, reason = "the power is -1022 to 1023, so the biased field is 1 to 2046")]
pub(crate) fn power_of_two(power: i32) -> Option<f64> {
    (-1022..=1023).contains(&power).then(|| f64::from_bits(((power + 1023) as u64) << 52))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/geom/src/infinite/tests.rs"]
mod tests;
