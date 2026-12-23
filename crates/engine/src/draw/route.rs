//! The right-angle route of a connector (ours, `docs/commands/connectors.md` "The route"; leaves
//! the legs to the application, makes a direction a lean), from the two ends and the way the connector leaves each (a connection point's
//! direction, snapped to an axis). **Rule 1** gives a free end a direction from the geometry (`directions`). **Rules 2 to 5** (`legs`): two ends that
//! face each other with the end ahead take a **Z**, out, across at the middle, and in (2); two at right angles whose corner is ahead of both an **L**
//! (3); two that leave the same way a **C**, out past both by the standoff and back in (4); anything else goes out of both ends by the standoff and
//! bridges between them (5). A Z between points that face no way and stand on their shapes' boxes crosses [`Turn::distance`] out of the end
//! [`zleg_end`] picks. **Rule 6: a route is never degenerate**: one that doubles back on itself or runs over its own
//! legs is replaced by the best bridge between the two standoff points (`detour`). Legs are horizontal or vertical, never slanted, and points that
//! repeat or lie on the line between their neighbours are dropped.

pub mod routing;

pub(super) mod hand;
pub(super) mod jump_settings;
pub(super) mod jumps;
pub(super) mod landing;
pub(super) mod obstacle;
pub(super) mod obstacle_detour;
pub(super) mod reroute;
pub(crate) mod routable;
pub(super) mod route_clear;
pub(crate) mod route_scene;
pub(super) mod rows;
pub(super) mod style;

use super::route_clear::Quad;

/// How far a connector goes straight out of an end before it turns, where it has to turn at once otherwise (drawing units).
pub(super) const STANDOFF: f64 = 0.25;

/// Coordinates closer than this are the same.
const EPS: f64 = 1.0e-9;

/// The most points a route has.
const MAX_POINTS: usize = 8;

/// The gap between the two boxes across the middle leg, in drawing inches, above [`ZLEG_BAND_LOW`] and at most [`ZLEG_BAND_HIGH`], in
/// which the leg stays near the end and not the begin (the table). The two bounds are a fit of the
/// readings, which give the lower one only to within [-0.25, -0.20] and the upper only to within [0.25, 0.45].
pub const ZLEG_BAND_LOW: f64 = -0.25;
pub const ZLEG_BAND_HIGH: f64 = 0.25;

/// A gap this near a bound of the band is on it: a pin and a width read from cells do not subtract to a bound exactly.
const ZLEG_TOLERANCE: f64 = 1.0e-6;

/// How far a middle leg of a bridge goes past both standoff points when it has to go around (rule 6).
pub(super) const JOG: f64 = STANDOFF;

/// What a bend costs in a bridge, in the units of length: fewer bends win among bridges of about one length.
pub(super) const BEND_COST: f64 = 0.5;

/// The way a connector leaves an end, along an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Right,
    Up,
    Left,
    Down,
}

/// An axis of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

/// The end of a connector that the middle leg of a Z stays near.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZlegEnd {
    Begin,
    End,
}

/// Where the middle leg of a Z crosses, in place of half way: `distance` out of the end `near`, along that end's way
/// out, in drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub distance: f64,
    pub near: ZlegEnd,
}

/// A point, in page coordinates (drawing units).
pub(crate) type P = (f64, f64);

impl Dir {
    /// The word the engine's commands take.
    pub const fn word(self) -> &'static str {
        match self {
            Dir::Right => "right",
            Dir::Left => "left",
            Dir::Up => "up",
            Dir::Down => "down",
        }
    }

    /// The axis direction nearest to the vector `(dx, dy)`: along x when the two are equally long. `None` for a vector of no length or one
    /// that is not a number.
    pub(super) fn from_vector(dx: f64, dy: f64) -> Option<Dir> {
        if !(dx.is_finite() && dy.is_finite()) || (dx.abs() < EPS && dy.abs() < EPS) {
            return None;
        }
        Some(if dx.abs() >= dy.abs() {
            if dx > 0.0 { Dir::Right } else { Dir::Left }
        } else if dy > 0.0 {
            Dir::Up
        } else {
            Dir::Down
        })
    }

    pub(super) fn horizontal(self) -> bool {
        matches!(self, Dir::Right | Dir::Left)
    }

    pub(super) fn opposite(self) -> Dir {
        match self {
            Dir::Right => Dir::Left,
            Dir::Left => Dir::Right,
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
        }
    }

    pub(super) fn vector(self) -> P {
        match self {
            Dir::Right => (1.0, 0.0),
            Dir::Left => (-1.0, 0.0),
            Dir::Up => (0.0, 1.0),
            Dir::Down => (0.0, -1.0),
        }
    }
}

/// The end a Z between two connection points turns near, from the boxes of the two shapes it is glued to, seen along
/// `across`, the axis the middle leg runs along (x for a level leg): the gap between the boxes' facing sides, positive where they stand
/// apart and negative where they overlap, picks the end when it is above [`ZLEG_BAND_LOW`] and at most [`ZLEG_BAND_HIGH`], and the begin
/// otherwise. A box with a corner that is no number picks the begin.
pub fn zleg_end(begin_box: &Quad, end_box: &Quad, across: Axis) -> ZlegEnd {
    let span = |quad: &Quad| {
        quad.iter().try_fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), p| {
            let v = match across {
                Axis::X => p.0,
                Axis::Y => p.1,
            };
            v.is_finite().then(|| (low.min(v), high.max(v)))
        })
    };
    let (Some(a), Some(b)) = (span(begin_box), span(end_box)) else { return ZlegEnd::Begin };
    let gap = a.0.max(b.0) - a.1.min(b.1);
    if gap > ZLEG_BAND_LOW + ZLEG_TOLERANCE && gap <= ZLEG_BAND_HIGH + ZLEG_TOLERANCE { ZlegEnd::End } else { ZlegEnd::Begin }
}

pub(crate) fn dot(a: P, b: P) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

pub(crate) fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}

pub(crate) fn distance(a: P, b: P) -> f64 {
    let d = sub(a, b);
    d.0.hypot(d.1)
}

pub(crate) fn distance_squared(a: P, b: P) -> f64 {
    dot(sub(a, b), sub(a, b))
}

pub(super) fn step(p: P, d: Dir, by: f64) -> P {
    let v = d.vector();
    (p.0 + v.0 * by, p.1 + v.1 * by)
}

/// The route from `b` (leaving along `bdir`) to `e` (leaving along `edir`, so arriving the other way): the points in order, first `b`
/// and last `e`, at most [`MAX_POINTS`]. A `turn` moves the middle leg of a Z out from the middle and plays no part in
/// any other shape of route. Non-finite input gives the two ends joined.
fn route(b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>, turn: Option<Turn>) -> Vec<P> {
    if !(b.0.is_finite() && b.1.is_finite() && e.0.is_finite() && e.1.is_finite()) {
        return vec![b, e];
    }
    // Rule 6: ends that meet are a connector of no length.
    if near(b, e) {
        return vec![b, e];
    }
    let (u, v) = directions(b, bdir, e, edir);
    let mut points = tidy(legs(b, u, e, v, turn));
    if flaws(&points) > 0 {
        let bridged = detour(b, u, e, v);
        if flaws(&bridged) < flaws(&points) {
            points = bridged;
        }
    }
    // Points that were dropped as repeats may differ from the ends by rounding: the route starts and ends exactly on them.
    if let Some(first) = points.first_mut() {
        *first = b;
    }
    if let Some(last) = points.last_mut() {
        *last = e;
    }
    points
}

/// Both directions, the free ones filled in (rule 1): a free end faces back along the other end's axis when the other end's direction points toward
/// it, and otherwise leaves sideways, on the side of the other end; two free ends run along the longer of the two distances.
pub(super) fn directions(b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>) -> (Dir, Dir) {
    let d = sub(e, b);
    match (bdir, edir) {
        (Some(u), Some(v)) => (u, v),
        (Some(u), None) => (u, if dot(d, u.vector()) > EPS { u.opposite() } else { sideways(u, sub(b, e)) }),
        (None, Some(v)) => (if dot(sub(b, e), v.vector()) > EPS { v.opposite() } else { sideways(v, d) }, v),
        (None, None) => {
            let along = Dir::from_vector(d.0, d.1).unwrap_or(Dir::Right);
            (along, along.opposite())
        }
    }
}

/// The direction across `along`'s axis that points the way `toward` does (up or right when it points neither).
fn sideways(along: Dir, toward: P) -> Dir {
    if along.horizontal() {
        if toward.1 >= 0.0 { Dir::Up } else { Dir::Down }
    } else if toward.0 >= 0.0 {
        Dir::Right
    } else {
        Dir::Left
    }
}

/// The corners between the ends, by the rules 2 to 5.
fn legs(b: P, u: Dir, e: P, v: Dir, turn: Option<Turn>) -> Vec<P> {
    if u == v {
        return c_shape(b, u, e);
    }
    if u == v.opposite() {
        return if dot(sub(e, b), u.vector()) >= -EPS { z_shape(b, u, e, turn) } else { behind_facing(b, u, e, v) };
    }
    // At right angles: the corner is on the line of `b` along `u` and the line of `e` along `v`.
    let corner = if u.horizontal() { (e.0, b.1) } else { (b.0, e.1) };
    if dot(sub(corner, b), u.vector()) >= -EPS && dot(sub(corner, e), v.vector()) >= -EPS { vec![b, corner, e] } else { behind_corner(b, u, e, v) }
}

/// Out, across at the middle, in (rule 2), or across where `turn` says.
fn z_shape(b: P, u: Dir, e: P, turn: Option<Turn>) -> Vec<P> {
    if u.horizontal() {
        let mx = crossing(b.0, e.0, turn);
        vec![b, (mx, b.1), (mx, e.1), e]
    } else {
        let my = crossing(b.1, e.1, turn);
        vec![b, (b.0, my), (e.0, my), e]
    }
}

/// Where the leg across a Z lies on the axis its ends leave along, which runs from `from` (the begin's) to `to` (the end's): half way,
/// or `turn.distance` from the end `turn` names, toward the other. Half way too where half the distance between them is less than the
/// turn distance, or the turn distance is not above 0. Two finite ends further out than half the largest number may add up (or, of two
/// signs, differ) by more than the largest number: where that makes the place an infinity, it is half way, each end halved first.
fn crossing(from: f64, to: f64, turn: Option<Turn>) -> f64 {
    let gap = to - from;
    let at = match turn {
        Some(Turn { distance, near }) if distance > 0.0 && gap.abs() / 2.0 >= distance => match near {
            ZlegEnd::Begin => from + distance.copysign(gap),
            ZlegEnd::End => to - distance.copysign(gap),
        },
        _ => (from + to) / 2.0,
    };
    // Both such ends are at least 2^970 in size, so halving each is exact and the sum of the halves lies between them.
    if at.is_finite() || !from.is_finite() || !to.is_finite() { at } else { from / 2.0 + to / 2.0 }
}

/// Out past both ends and back in (rule 4).
fn c_shape(b: P, u: Dir, e: P) -> Vec<P> {
    let v = u.vector();
    let reach = dot(b, v).max(dot(e, v)) + STANDOFF;
    if u.horizontal() {
        let x = reach * v.0;
        vec![b, (x, b.1), (x, e.1), e]
    } else {
        let y = reach * v.1;
        vec![b, (b.0, y), (e.0, y), e]
    }
}

/// Ends that face each other with `e` behind `b`: out of both by the standoff, and across at the middle of the other axis (rule 5).
fn behind_facing(b: P, u: Dir, e: P, v: Dir) -> Vec<P> {
    let (bs, es) = (step(b, u, STANDOFF), step(e, v, STANDOFF));
    if u.horizontal() {
        let my = (b.1 + e.1) / 2.0;
        vec![b, bs, (bs.0, my), (es.0, my), es, e]
    } else {
        let mx = (b.0 + e.0) / 2.0;
        vec![b, bs, (mx, bs.1), (mx, es.1), es, e]
    }
}

/// Ends at right angles whose corner is behind one of them: out of both by the standoff and across (rule 5).
fn behind_corner(b: P, u: Dir, e: P, v: Dir) -> Vec<P> {
    let (bs, es) = (step(b, u, STANDOFF), step(e, v, STANDOFF));
    if u.horizontal() { vec![b, bs, (bs.0, es.1), es, e] } else { vec![b, bs, (es.0, bs.1), es, e] }
}

pub(super) fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < EPS && (a.1 - b.1).abs() < EPS
}

/// How many things are wrong with a route: a zero-length leg, a leg that doubles back on the one before it, and a leg that runs over another
/// on the same line. A route with none is clean.
pub(super) fn flaws(points: &[P]) -> usize {
    let mut count = points.windows(2).filter(|w| near(w[0], w[1])).count();
    count += points
        .windows(3)
        .filter(|w| {
            let (a, b) = (sub(w[1], w[0]), sub(w[2], w[1]));
            (a.0 * b.1 - a.1 * b.0).abs() < EPS && dot(a, b) < 0.0
        })
        .count();
    let legs: Vec<(P, P)> = points.windows(2).map(|w| (w[0], w[1])).collect();
    for (i, a) in legs.iter().enumerate() {
        for b in legs.iter().skip(i + 2) {
            if runs_over(*a, *b) {
                count += 1;
            }
        }
    }
    count
}

/// Whether two legs lie on one horizontal or one vertical line and share a stretch of it.
fn runs_over(a: (P, P), b: (P, P)) -> bool {
    let shared = |lo1: f64, hi1: f64, lo2: f64, hi2: f64| lo1.max(lo2) < hi1.min(hi2) - EPS;
    let flat = |l: (P, P)| (l.0.1 - l.1.1).abs() < EPS;
    let upright = |l: (P, P)| (l.0.0 - l.1.0).abs() < EPS;
    if flat(a) && flat(b) && (a.0.1 - b.0.1).abs() < EPS {
        return shared(a.0.0.min(a.1.0), a.0.0.max(a.1.0), b.0.0.min(b.1.0), b.0.0.max(b.1.0));
    }
    if upright(a) && upright(b) && (a.0.0 - b.0.0).abs() < EPS {
        return shared(a.0.1.min(a.1.1), a.0.1.max(a.1.1), b.0.1.min(b.1.1), b.0.1.max(b.1.1));
    }
    false
}

pub(super) fn length_of(points: &[P]) -> f64 {
    points.windows(2).map(|w| (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs()).sum()
}

/// Rule 6: out of both ends by a standoff, and a bridge between the two standoff points that is a middle leg across, along a vertical line (an
/// `x`) or a horizontal one (a `y`) chosen from the middle, each standoff point's own and one [`JOG`] past both. A standoff is
/// [`STANDOFF`], or shorter where two ends are so close that the full one would run over the other's (half the gap between them in `x` or
/// in `y`), or none. The best has the fewest flaws (a route that does not leave along an end's direction counts one, any other flaw two),
/// then the least of length and [`BEND_COST`] for each bend.
#[expect(clippy::cast_precision_loss, reason = "a detour candidate has at most six points, exact in f64")]
fn detour(b: P, u: Dir, e: P, v: Dir) -> Vec<P> {
    let across = |a: f64, c: f64| [(a + c) / 2.0, a, c, a.max(c) + JOG, a.min(c) - JOG];
    let standoffs: Vec<f64> = [STANDOFF, (b.0 - e.0).abs() / 2.0, (b.1 - e.1).abs() / 2.0, 0.0]
        .into_iter()
        .filter(|s| s.is_finite() && *s >= 0.0 && *s <= STANDOFF)
        .collect();
    let leaves = |points: &[P]| match (points.first(), points.get(1), points.last(), points.len().checked_sub(2).and_then(|i| points.get(i))) {
        (Some(&a), Some(&a2), Some(&z), Some(&z1)) => dot(sub(a2, a), u.vector()) > 0.0 && dot(sub(z, z1), v.vector()) < 0.0,
        _ => false,
    };
    let mut best: Option<(usize, f64, Vec<P>)> = None;
    let mut consider = |points: Vec<P>| {
        let flawed = 2 * flaws(&points) + usize::from(!leaves(&points));
        let price = length_of(&points) + BEND_COST * points.len().saturating_sub(2) as f64;
        if best.as_ref().is_none_or(|(f, c, _)| flawed < *f || (flawed == *f && price < *c)) {
            best = Some((flawed, price, points));
        }
    };
    for &out in &standoffs {
        for &back in &standoffs {
            let (bs, es) = (step(b, u, out), step(e, v, back));
            for x in across(bs.0, es.0) {
                consider(tidy(vec![b, bs, (x, bs.1), (x, es.1), es, e]));
            }
            for y in across(bs.1, es.1) {
                consider(tidy(vec![b, bs, (bs.0, y), (es.0, y), es, e]));
            }
        }
    }
    best.map_or_else(|| vec![b, e], |(_, _, points)| points)
}

/// Drops repeated points and points on the line between their neighbours, and keeps at most [`MAX_POINTS`].
pub(super) fn tidy(points: Vec<P>) -> Vec<P> {
    let mut out = tidy_all(points);
    out.truncate(MAX_POINTS);
    out
}

/// [`tidy`] without the limit on the points: for a route read from rows, or edited by hand.
pub(super) fn tidy_all(points: Vec<P>) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(points.len());
    for p in points {
        if out.last().is_some_and(|last| (last.0 - p.0).abs() < EPS && (last.1 - p.1).abs() < EPS) {
            continue;
        }
        while let [.., a, b] = out[..] {
            let (ab, bp) = (sub(b, a), sub(p, b));
            if (ab.0 * bp.1 - ab.1 * bp.0).abs() < EPS && dot(ab, bp) > 0.0 {
                out.pop();
            } else {
                break;
            }
        }
        out.push(p);
    }
    // A route whose ends meet is still two points: a connector of no length.
    if out.len() == 1 {
        let only = out[0];
        out.push(only);
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/route/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/engine/src/draw/route/kani_proofs.rs"]
mod kani_proofs;
