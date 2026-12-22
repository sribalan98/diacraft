//! The cubic of a curved connector: the control points a right-angle route gives, their knots, and the line they draw.
//!
//! The curve is clamped, of degree 3, and every weight is 1. Its control points are the route's vertices, with a quarter point on each end leg of a route of one or two legs, and with
//! the midpoint of each long leg of a route of more. Each knot past the fourth adds a third of the distance between two control points three places apart.

use diacraft_geom::NurbsCurve;
use diacraft_geom::kurbo::Point;

use crate::draw::route::{P, distance};

/// A leg of a route of three legs or more takes its midpoint when it is more than this many times as long as the shorter of the legs beside it.
const LONG_LEG: f64 = 5.0;

/// Lengths that differ by less than this are the same: the rounding of a route carried into a connector's frame, and of cells rounded to nine places.
const SAME: f64 = 1.0e-6;

/// The straight pieces that stand for each span of the curve.
const PIECES: u32 = 8;

/// The point `share` of the way from `a` to `b`.
fn between(a: P, b: P, share: f64) -> P {
    (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
}

/// The control points of the curve a curved connector draws along the right-angle `route` (its begin, each corner and its end). A route of no length is its two ends.
pub(crate) fn control_points(route: &[P]) -> Vec<P> {
    let vertices = vertices(route);
    match *vertices.as_slice() {
        [a, b] => vec![a, between(a, b, 0.25), between(a, b, 0.75), b],
        [a, corner, b] => vec![a, between(a, corner, 0.25), corner, between(corner, b, 0.75), b],
        _ if vertices.len() >= 4 => with_midpoints(&vertices),
        _ => route.first().into_iter().chain(route.get(1..).and_then(<[P]>::last)).copied().collect(),
    }
}

/// The begin, every corner and the end of the route `vertices`, with the midpoint of each long leg.
fn with_midpoints(vertices: &[P]) -> Vec<P> {
    let lengths: Vec<f64> = vertices.windows(2).map(|leg| leg.first().zip(leg.last()).map_or(0.0, |(a, b)| distance(*a, *b))).collect();
    let mut out: Vec<P> = vertices.first().copied().into_iter().collect();
    for (at, (leg, &length)) in vertices.windows(2).zip(&lengths).enumerate() {
        let &[a, b] = leg else { continue };
        let before = at.checked_sub(1).and_then(|i| lengths.get(i));
        let shortest = before.into_iter().chain(lengths.get(at + 1)).copied().fold(f64::INFINITY, f64::min);
        if length - LONG_LEG * shortest > SAME {
            out.push(between(a, b, 0.5));
        }
        out.push(b);
    }
    out
}

/// `points` without the repeats and the points that lie between their neighbours (item 9), to the tolerance of rows rounded to nine places.
fn vertices(points: &[P]) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(points.len());
    for &p in points {
        if out.last().is_some_and(|&last| distance(last, p) < SAME) {
            continue;
        }
        while let [.., a, b] = out[..] {
            if on_leg(a, p, b) {
                out.pop();
            } else {
                break;
            }
        }
        out.push(p);
    }
    out
}

/// Whether `p` lies on the leg from `a` to `b`.
fn on_leg(a: P, b: P, p: P) -> bool {
    let length = distance(a, b);
    if length < SAME {
        return distance(a, p) < SAME;
    }
    let (ux, uy) = ((b.0 - a.0) / length, (b.1 - a.1) / length);
    let (x, y) = (p.0 - a.0, p.1 - a.1);
    let along = x * ux + y * uy;
    (x * uy - y * ux).abs() < SAME && along > -SAME && along < length + SAME
}

/// The control points a cubic is written with: three points double the middle one, since a cubic needs four.
pub(crate) fn polygon(control: &[P]) -> Vec<P> {
    match *control {
        [a, middle, b] => vec![a, middle, middle, b],
        _ => control.to_vec(),
    }
}

/// The listed knots of the clamped cubic on `control`: four 0s, then one for each control point past the fourth, each the one before plus a third of the distance between two
/// control points three places apart. The last is then implied three more times.
pub(crate) fn knots(control: &[P]) -> Vec<f64> {
    let mut out = vec![0.0; 4];
    let mut last = 0.0;
    for four in control.windows(4) {
        if let &[a, _, _, b] = four {
            last += distance(a, b) / 3.0;
            out.push(last);
        }
    }
    out
}

/// The line the cubic on `control` draws, as straight pieces. Points that give no cubic (two, or a route of no length) are joined as they are.
pub(crate) fn sample(control: &[P]) -> Vec<P> {
    let control = polygon(control);
    let knots = knots(&control);
    let points = control.iter().map(|&(x, y)| Point::new(x, y)).collect();
    let Ok(curve) = NurbsCurve::new(3.0, points, vec![1.0; control.len()], &knots) else { return control };
    let mut out: Vec<P> = control.first().copied().into_iter().collect();
    for span in knots.windows(2) {
        let &[from, to] = span else { continue };
        if to <= from {
            continue;
        }
        for piece in 1..=PIECES {
            let at = curve.eval(from + (to - from) * f64::from(piece) / f64::from(PIECES));
            out.push((at.x, at.y));
        }
    }
    out
}

/// The line a curved connector draws along the right-angle `route`, as straight pieces: the picture of the Layout and Routing tab draws the connector the page would.
pub fn curved_line(route: &[P]) -> Vec<P> {
    sample(&control_points(route))
}

/// The route `control` was made from, when it is the control points gives that route. A copy in a format whose curves are drawn through the route's own points takes it.
pub(crate) fn route_of(control: &[P]) -> Option<Vec<P>> {
    let route = vertices(control);
    let made = control_points(&route);
    (made.len() == control.len() && made.iter().zip(control).all(|(a, b)| distance(*a, *b) < SAME)).then_some(route)
}

/// Whether the curve on `control` is the straight line from its first point to its last: every control point lies on it, none behind the one before.
pub(crate) fn is_straight(control: &[P]) -> bool {
    let (Some(&a), Some(&b)) = (control.first(), control.last()) else { return false };
    let mut before = a;
    control.iter().all(|&p| {
        let ok = on_leg(a, b, p) && distance(a, p) + SAME >= distance(a, before);
        before = p;
        ok
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/rows/cubic/tests.rs"]
mod tests;
