//! A route goes round the boxes of the shapes its ends are glued to, and not through them (`docs/commands/connectors.md` "Round
//! the glued shapes").
//!
//! A connection point faces a way ([`crate::draw::read::ConnectionPoint`]) that a flip or a turn can carry to the far side of its shape, so rules 1
//! to 6 of [`crate::draw::route`] may lay a leg across it. Here the two boxes are known: a route that enters neither is kept, else
//! the shortest clear candidate wins by length and [`route::BEND_COST`] for each bend, the first of a tie. An end inside its box, or leaving it
//! inwards, has no box to leave, and with no clear candidate the route of rules 1 to 6 stands. The two boxes are the only obstacles here.

use crate::draw::route::{self, BEND_COST, Dir, JOG, P, STANDOFF, Turn, directions, dot, flaws, length_of, near, step, sub, tidy};

/// A leg that only grazes a box, or touches its edge, is not inside it.
const INSET: f64 = 1.0e-6;

/// How far a middle leg of a way round keeps from the boxes (the specifications' `LineToNode` of a quarter-inch page is 0.125):
/// it lies on a line a [`JOG`] from a box's edge, and a line nearer than this is no candidate.
const CLEARANCE: f64 = 0.125;

/// A shape's box on the page: its four corners, in order round it (either way).
pub type Quad = [P; 4];

/// The points of a route that stays out of the boxes: [`route::route`] (with its `turn`), or the shortest way round when that enters one.
pub fn route_clear(b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>, begin_box: Option<&Quad>, end_box: Option<&Quad>, turn: Option<Turn>) -> Vec<P> {
    let plain = route::route(b, bdir, e, edir, turn);
    if !(b.0.is_finite() && b.1.is_finite() && e.0.is_finite() && e.1.is_finite()) || near(b, e) {
        return plain;
    }
    let (u, v) = directions(b, bdir, e, edir);
    let boxes: Vec<&Quad> = [begin_box.filter(|q| leaves(q, b, u)), end_box.filter(|q| leaves(q, e, v))].into_iter().flatten().collect();
    if boxes.is_empty() || clear(&plain, &boxes, 0.0) {
        return plain;
    }
    around(b, u, e, v, &boxes).unwrap_or(plain)
}

/// Whether an end on `quad` can leave it along `out`: it is not inside the box, and a step out is not either.
fn leaves(quad: &Quad, at: P, out: Dir) -> bool {
    !inside(quad, at, INSET) && !inside(quad, step(at, out, 1.0e-3), INSET)
}

/// Whether a leg of `points` goes through a shape the route is glued to: the boxes of the shapes at the begin `b` and the end `e` (leaving out a box its end is
/// inside of, or leaves inwards: that box is no obstacle, as in [`route_clear`]), and the route held to them as [`route_clear`] holds a route it makes.
/// A connector set to reroute on crossover (or as needed) is routed again when this is so.
pub fn crosses(points: &[P], b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>, begin_box: Option<&Quad>, end_box: Option<&Quad>) -> bool {
    if points.len() < 2 || !(b.0.is_finite() && b.1.is_finite() && e.0.is_finite() && e.1.is_finite()) {
        return false;
    }
    let (u, v) = directions(b, bdir, e, edir);
    let boxes: Vec<&Quad> = [begin_box.filter(|q| leaves(q, b, u)), end_box.filter(|q| leaves(q, e, v))].into_iter().flatten().collect();
    !boxes.is_empty() && !clear(points, &boxes, 0.0)
}

/// Whether `p` is inside the box by more than `margin` (a distance).
fn inside(quad: &Quad, p: P, margin: f64) -> bool {
    let Some(sign) = winding(quad) else { return false };
    (0..4).all(|i| {
        let (a, b) = (quad[i], quad[(i + 1) % 4]);
        let edge = sub(b, a);
        let length = edge.0.hypot(edge.1);
        length > 0.0 && sign * (edge.0 * (p.1 - a.1) - edge.1 * (p.0 - a.0)) / length > margin
    })
}

/// 1 for a box whose corners go counterclockwise, -1 clockwise, `None` for one of no area.
fn winding(quad: &Quad) -> Option<f64> {
    let area: f64 = (0..4).map(|i| quad[i].0 * quad[(i + 1) % 4].1 - quad[(i + 1) % 4].0 * quad[i].1).sum();
    (area.is_finite() && area.abs() > 1.0e-12).then(|| area.signum())
}

/// Whether the segment `a` to `b` goes into the box grown by `margin` on every side (a distance).
fn enters_beyond(a: P, b: P, quad: &Quad, margin: f64) -> bool {
    let Some(sign) = winding(quad) else { return false };
    let d = sub(b, a);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for i in 0..4 {
        let (p, q) = (quad[i], quad[(i + 1) % 4]);
        let edge = sub(q, p);
        let length = edge.0.hypot(edge.1);
        if length <= 0.0 {
            continue;
        }
        // The side's normal pointing in, and how far inside the side the segment starts and how fast it goes in.
        let n = (-edge.1 / length * sign, edge.0 / length * sign);
        let start = dot(n, sub(a, p)) + margin - INSET;
        let rate = dot(n, d);
        if rate.abs() < 1.0e-15 {
            if start < 0.0 {
                return false;
            }
            continue;
        }
        let at = -start / rate;
        if rate > 0.0 { from = from.max(at) } else { to = to.min(at) }
    }
    to - from > 1.0e-9
}

/// Whether no leg of the route enters any of the boxes grown by `margin`; the first and the last leg, which stand on the boxes of their ends, are held
/// to the boxes themselves.
fn clear(points: &[P], boxes: &[&Quad], margin: f64) -> bool {
    let last = points.len().saturating_sub(2);
    points.windows(2).enumerate().all(|(i, w)| {
        let margin = if i == 0 || i == last { 0.0 } else { margin };
        boxes.iter().all(|quad| !enters_beyond(w[0], w[1], quad, margin))
    })
}

/// The extent of a box: left, bottom, right, top.
fn extent(quad: &Quad) -> (f64, f64, f64, f64) {
    let xs = quad.iter().map(|p| p.0);
    let ys = quad.iter().map(|p| p.1);
    (
        xs.clone().fold(f64::INFINITY, f64::min),
        ys.clone().fold(f64::INFINITY, f64::min),
        xs.fold(f64::NEG_INFINITY, f64::max),
        ys.fold(f64::NEG_INFINITY, f64::max),
    )
}

/// The lines a middle leg may lie on, in the order they are tried: the middle between the two standoff points, each standoff point's own, a standoff
/// past each box's edges, and past both standoff points. `low` and `high` pick the box edges of one axis.
fn lines(a: f64, c: f64, boxes: &[&Quad], span: impl Fn(&Quad) -> (f64, f64)) -> Vec<f64> {
    let mut out = vec![(a + c) / 2.0, a, c];
    for quad in boxes {
        let (low, high) = span(quad);
        out.push(high + JOG);
        out.push(low - JOG);
    }
    out.push(a.max(c) + JOG);
    out.push(a.min(c) - JOG);
    let mut kept: Vec<f64> = Vec::with_capacity(out.len());
    for line in out {
        if line.is_finite() && !kept.iter().any(|k| (k - line).abs() < 1.0e-9) {
            kept.push(line);
        }
    }
    kept
}

/// The shortest clear route of the family: out of each end by a standoff, then three middle legs (across, along, across, or the reverse) on the
/// ends' own lines, the middle between them, or a standoff past each box and past both ends. The full standoff at both ends is tried first, and a
/// half one where that finds nothing.
fn around(b: P, u: Dir, e: P, v: Dir, boxes: &[&Quad]) -> Option<Vec<P>> {
    let half = STANDOFF / 2.0;
    [(STANDOFF, STANDOFF), (half, STANDOFF), (STANDOFF, half), (half, half)]
        .into_iter()
        .find_map(|(out, back)| shortest(b, u, e, v, boxes, out, back))
}

#[expect(clippy::cast_precision_loss, reason = "a candidate way has at most seven points, exact in f64")]
fn shortest(b: P, u: Dir, e: P, v: Dir, boxes: &[&Quad], out: f64, back: f64) -> Option<Vec<P>> {
    let (bs, es) = (step(b, u, out), step(e, v, back));
    let xs = lines(bs.0, es.0, boxes, |q| {
        let x = extent(q);
        (x.0, x.2)
    });
    let ys = lines(bs.1, es.1, boxes, |q| {
        let x = extent(q);
        (x.1, x.3)
    });
    let mut best: Option<(f64, Vec<P>)> = None;
    let mut consider = |points: Vec<P>| {
        let points = tidy(points);
        let leaves = points.get(1).is_some_and(|second| dot(sub(*second, b), u.vector()) > 0.0);
        let arrives = points.len().checked_sub(2).and_then(|i| points.get(i)).is_some_and(|before| dot(sub(e, *before), v.vector()) < 0.0);
        if !leaves || !arrives || flaws(&points) > 0 || !clear(&points, boxes, CLEARANCE) {
            return;
        }
        let price = length_of(&points) + BEND_COST * points.len().saturating_sub(2) as f64;
        if best.as_ref().is_none_or(|(least, _)| price < *least - 1.0e-12) {
            best = Some((price, points));
        }
    };
    // Across, along, across: out of `bs` to a line `y`, along it to a line `x`, and across to `es`'s height.
    for &y in &ys {
        for &x in &xs {
            consider(vec![b, bs, (bs.0, y), (x, y), (x, es.1), es, e]);
        }
    }
    // Along, across, along.
    for &x in &xs {
        for &y in &ys {
            consider(vec![b, bs, (x, bs.1), (x, y), (es.0, y), es, e]);
        }
    }
    best.map(|(_, points)| points)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/route_clear/tests.rs"]
mod tests;
