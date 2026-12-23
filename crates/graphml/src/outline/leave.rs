//! Where a line from inside an outline leaves it: an edge is drawn up to the outline of its node, and not to the point inside it that the file names.

use super::Outline;

/// The radius of the corners of a rounded box, in the file's units.
pub const CORNER_RADIUS: f64 = 5.0;

/// How far outside an outline a point may be and still be on it, in the file's units.
const ON_IT: f64 = 1.0e-6;

type P = (f64, f64);

impl Outline {
    /// Where the line from `from` to `to` leaves the outline of a box of `size`. Points are from the middle of the box, y up. `None` when `from` is outside the outline, and when the line ends
    /// before it leaves.
    pub fn leave(self, size: P, from: P, to: P) -> Option<P> {
        let way = minus(to, from);
        let share = match self {
            Outline::Ellipse => leave_ellipse(size, from, way),
            Outline::Rounded => leave_rounded(size, from, way),
            _ => leave_corners(self.corners(), size, from, way),
        }?;
        let at = (from.0 + way.0 * share, from.1 + way.1 * share);
        (at.0.is_finite() && at.1.is_finite()).then_some(at)
    }
}

fn minus(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}

fn cross(a: P, b: P) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

/// The share of `way` after which a line from `from` first goes out through a side of the polygon `corners`, shares of a box of `size`.
fn leave_corners(corners: &[P], size: P, from: P, way: P) -> Option<f64> {
    let place = |share: &P| ((share.0 - 0.5) * size.0, (share.1 - 0.5) * size.1);
    let sides = || corners.iter().zip(corners.iter().cycle().skip(1)).map(|(a, b)| (place(a), place(b)));
    if !is_inside(sides(), from) {
        return None;
    }
    let mut first: Option<f64> = None;
    for (a, b) in sides() {
        let side = minus(b, a);
        // The inside is on the left of a side, so a line that goes to its right goes out.
        let out = cross(way, side);
        if out <= 0.0 {
            continue;
        }
        let to_side = minus(a, from);
        let along_way = cross(to_side, side) / out;
        let along_side = cross(to_side, way) / out;
        // How much of a side or of the way the tolerance is.
        let slack = |length: f64| if length > 0.0 { ON_IT / length } else { 0.0 };
        let (on_way, on_side) = (slack(way.0.hypot(way.1)), slack(side.0.hypot(side.1)));
        if (-on_way..=1.0).contains(&along_way) && (-on_side..=1.0 + on_side).contains(&along_side) {
            first = Some(first.map_or(along_way, |found| found.min(along_way)));
        }
    }
    first.map(|share| share.max(0.0))
}

/// Whether `at` is inside the polygon with `sides`, or on one of them.
fn is_inside(sides: impl Iterator<Item = (P, P)>, at: P) -> bool {
    let mut inside = false;
    for (a, b) in sides {
        if distance(a, b, at) <= ON_IT {
            return true;
        }
        // Each side that a level line to the right meets takes it from one side of the outline to the other.
        if (a.1 > at.1) != (b.1 > at.1) && at.0 < a.0 + (at.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
        }
    }
    inside
}

/// How far `at` is from the side from `a` to `b`.
fn distance(a: P, b: P, at: P) -> f64 {
    let (side, to) = (minus(b, a), minus(at, a));
    let square = side.0 * side.0 + side.1 * side.1;
    let along = if square > 0.0 { ((to.0 * side.0 + to.1 * side.1) / square).clamp(0.0, 1.0) } else { 0.0 };
    (to.0 - side.0 * along).hypot(to.1 - side.1 * along)
}

/// [`leave_corners`] for the ellipse that fills the box.
fn leave_ellipse(size: P, from: P, way: P) -> Option<f64> {
    let round = |p: P| (p.0 / (size.0 * 0.5), p.1 / (size.1 * 0.5));
    let (at, way) = (round(from), round(way));
    let past = at.0 * at.0 + at.1 * at.1 - 1.0;
    if past > ON_IT {
        return None;
    }
    let square = way.0 * way.0 + way.1 * way.1;
    let toward = at.0 * way.0 + at.1 * way.1;
    let share = (-toward + (toward * toward - square * past).max(0.0).sqrt()) / square;
    (share.is_finite() && share <= 1.0).then_some(share.max(0.0))
}

/// [`leave_corners`] for the box with rounded corners: no side of it goes back in, so the line is inside up to one place and outside after it.
fn leave_rounded(size: P, from: P, way: P) -> Option<f64> {
    let half = (size.0 * 0.5, size.1 * 0.5);
    let radius = CORNER_RADIUS.min(half.0).min(half.1);
    let outside = |share: f64| {
        let at = (from.0 + way.0 * share, from.1 + way.1 * share);
        // How far it is from the box that the middles of the corners' arcs are on.
        (at.0.abs() - (half.0 - radius)).max(0.0).hypot((at.1.abs() - (half.1 - radius)).max(0.0)) - radius
    };
    if outside(0.0) > ON_IT || outside(1.0) <= 0.0 {
        return None;
    }
    const HALVINGS: usize = 48;
    let (mut inside, mut past) = (0.0_f64, 1.0_f64);
    for _ in 0..HALVINGS {
        let middle = (inside + past) * 0.5;
        if outside(middle) > 0.0 { past = middle } else { inside = middle }
    }
    Some(inside)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/graphml/src/outline/leave/tests.rs"]
mod tests;
