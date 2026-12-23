//! The cubic of a curved connector over points as `(x, y)`: the control points a right-angle route gives, and their knots.
//!
//! The curve is clamped, of degree 3, and every weight is 1. Its control points are the route's vertices, with a quarter point on each end leg of a route of one or two legs, and with
//! the midpoint of each long leg of a route of more. Each knot past the fourth adds a third of the distance between two control points three places apart.

/// Lengths that differ by less than this are the same: the rounding of a route carried into a connector's frame, and of cells rounded to nine places.
pub const SAME: f64 = 1.0e-6;

/// A leg of a route of three legs or more takes its midpoint when it is more than this many times as long as the shorter of the legs beside it.
const LONG_LEG: f64 = 5.0;

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// The point `share` of the way from `a` to `b`.
fn between(a: (f64, f64), b: (f64, f64), share: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
}

/// The control points of the curve a curved connector draws along the right-angle `route` (its begin, each corner and its end). A route of no length is its two ends.
pub fn control_points(route: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let vertices = vertices(route);
    match *vertices.as_slice() {
        [a, b] => vec![a, between(a, b, 0.25), between(a, b, 0.75), b],
        [a, corner, b] => vec![a, between(a, corner, 0.25), corner, between(corner, b, 0.75), b],
        _ if vertices.len() >= 4 => with_midpoints(&vertices),
        _ => route.first().into_iter().chain(route.get(1..).and_then(<[(f64, f64)]>::last)).copied().collect(),
    }
}

/// The begin, every corner and the end of the route `vertices`, with the midpoint of each long leg.
fn with_midpoints(vertices: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let lengths: Vec<f64> = vertices.windows(2).map(|leg| leg.first().zip(leg.last()).map_or(0.0, |(a, b)| distance(*a, *b))).collect();
    let mut out: Vec<(f64, f64)> = vertices.first().copied().into_iter().collect();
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
pub fn vertices(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(points.len());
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
pub fn on_leg(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> bool {
    let length = distance(a, b);
    if length < SAME {
        return distance(a, p) < SAME;
    }
    let (ux, uy) = ((b.0 - a.0) / length, (b.1 - a.1) / length);
    let (x, y) = (p.0 - a.0, p.1 - a.1);
    let along = x * ux + y * uy;
    (x * uy - y * ux).abs() < SAME && along > -SAME && along < length + SAME
}

/// The listed knots of the clamped cubic on `control`: four 0s, then one for each control point past the fourth, each the one before plus a third of the distance between two
/// control points three places apart. The last is then implied three more times.
pub fn knots(control: &[(f64, f64)]) -> Vec<f64> {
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
