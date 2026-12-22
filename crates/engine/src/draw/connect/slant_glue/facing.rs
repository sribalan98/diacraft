//! Where the ends of a right-angle connector DiaCraft routes go when it is glued to the whole of two shapes whose boxes share a stretch of one axis
//! and no line of that stretch meets both outlines near their box sides (after a change;  `docs/commands/connectors.md`, "On a slant or side by side").
//!
//! Each end goes to a connection point on the side of its box that faces the other box: of all such pairs, the two nearest each other, the first of
//! equals (the begin's points in their rows' order, then the end's). No end leaves by a side that faces away, so the route does not turn back across
//! the shape's own lines. A shape with points but none on its facing side offers those not on the side facing away; a shape with none offers the
//! place of its facing side nearest the middle of the other box, where an end on a shape with no point goes. A shape
//! whose points all stand on the side facing away gives `None`, and the ends take the rules of boxes that overlap.

use super::{Box2, P, shared_pair};

/// A connection point this near a side of its box (drawing inches) stands on it: the reach of `glue.rs`'s `AT_POINT`, by which a point on its box's outline leaves by that side.
const ON_SIDE: f64 = 1.0e-4;

/// Lengths closer than this are equal, as in `glue.rs`.
const NEAR: f64 = 1.0e-9;

/// One box seen along the leg: its side that faces the other box and its far side, as coordinates along the leg, and its stretch across the leg.
#[derive(Clone, Copy, Debug)]
struct Seen {
    side: f64,
    far: f64,
    across: (f64, f64),
}

/// The places shape `seen` offers an end, its connection points being `points` (on the page) and the middle of the other box `toward`, the leg being level when `level`.
fn offered(seen: Seen, points: &[P], toward: P, level: bool) -> Vec<P> {
    let along = |p: P| if level { p.0 } else { p.1 };
    let on = |p: P, at: f64| (along(p) - at).abs() <= ON_SIDE;
    if points.is_empty() {
        let across = if level { toward.1 } else { toward.0 };
        let middle = across.clamp(seen.across.0.min(seen.across.1), seen.across.0.max(seen.across.1));
        return vec![if level { (seen.side, middle) } else { (middle, seen.side) }];
    }
    let facing: Vec<P> = points.iter().copied().filter(|p| on(*p, seen.side)).collect();
    if !facing.is_empty() {
        return facing;
    }
    points.iter().copied().filter(|p| !on(*p, seen.far)).collect()
}

/// The places of the begin, on box `a` whose connection points are `points[0]`, and of the end, on box `b` whose points are `points[1]` (on the page),
/// when the boxes share a stretch of one axis and are apart on the other (see the module's words). `None` for boxes that do not, for a shape whose points all stand on its
/// side that faces away, and for numbers that are not ones.
pub(crate) fn facing_pair(a: Box2, b: Box2, points: [&[P]; 2]) -> Option<(P, P)> {
    let (pa, pb) = shared_pair(a, b)?;
    // `shared_pair` puts both ends at one height on a level leg, and both at one x on an upright one, the boxes being apart along it.
    let level = (pa.1 - pb.1).abs() <= NEAR;
    let along = |p: P| if level { p.0 } else { p.1 };
    let seen = |(lo, hi): Box2, side: P| {
        let (lo_along, hi_along) = (along(lo), along(hi));
        let side = along(side);
        let far = if (side - hi_along).abs() <= (side - lo_along).abs() { lo_along } else { hi_along };
        Seen { side, far, across: if level { (lo.1, hi.1) } else { (lo.0, hi.0) } }
    };
    let middle = |(lo, hi): Box2| ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
    let first = offered(seen(a, pa), points[0], middle(b), level);
    let second = offered(seen(b, pb), points[1], middle(a), level);
    let mut best: Option<(f64, P, P)> = None;
    for p in &first {
        for q in &second {
            let d = (q.0 - p.0).powi(2) + (q.1 - p.1).powi(2);
            if d.is_finite() && best.is_none_or(|(least, _, _)| d < least) {
                best = Some((d, *p, *q));
            }
        }
    }
    best.map(|(_, p, q)| (p, q))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/facing/tests.rs"]
mod tests;
