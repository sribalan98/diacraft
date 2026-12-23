//! Where the end of an `.odg` connector glued to the whole of a shape goes, as LibreOffice puts it (`docs/commands/connectors.md`, "Where
//! an end on a whole shape goes"). LibreOffice places such an end itself whenever it loads the file, so DiaCraft places it there too; the VSDX rule
//! (`glue.rs`) is for every other connector.
//!
//! An end goes to one of the shape's four standard glue points ([`Target::of`]), numbered as LibreOffice numbers them ([`id_of`]), the lower numbers
//! first of equals. [`pair`] places two whole ends by the best right-angled route for a standard or curved connector ([`ESCAPE`], [`MARGIN`],
//! [`BEND_PENALTY`], [`SHORT_PENALTY`], [`ACROSS_TIE`]) and by the least distance along the axes for a straight or three-line one ([`STUB`]);
//! [`toward`] places one whole end. Lengths are page inches. The rule is LibreOffice 26.8.2.2's, measured as a black box (13,272 connectors between
//! two boxes on a grid of places, 62,200 with each pair of points forced, and turned, elliptic and custom shapes); [`pair`] and [`toward`] say how
//! far it agrees.

use crate::draw::route::{P, dot, sub};

/// The least a route leaves a shape by: 0.51 cm (LibreOffice's escape of 0.5 cm and a hundredth of a millimetre past it, measured: a leg of 0.505 cm is short, a gap of 1.015 cm too narrow).
pub(crate) const ESCAPE: f64 = 0.51 / 2.54;

/// The leg a three-line connector, and a route round both shapes, leaves a point by: 0.51 cm.
pub(crate) const STUB: f64 = 0.51 / 2.54;

/// The room round a shape that a route keeps out of: 0.5 cm.
pub(crate) const MARGIN: f64 = 0.5 / 2.54;

/// What a route of one bend counts more than its length: 1.5 cm (any value above 1.0 cm and up to 2.0 cm gives the same picks on every measured pair).
pub(crate) const BEND_PENALTY: f64 = 1.5 / 2.54;

/// What a route that leaves a shape by less than [`ESCAPE`] counts more, besides: 1.5 cm (LibreOffice takes such a bend beside a point glued close to the shape, rather than a
/// route round it, and not where another bend leaves both shapes by enough: any value from 0.6 cm to 2.5 cm gives the same picks on every measured case).
pub(crate) const SHORT_PENALTY: f64 = 1.5 / 2.54;

/// How much wider the gap across must be than the gap up or down for a tie of two routes across (shapes whose widths add up to their heights) to go
/// across: 0.3 cm; else the route goes up or down. LibreOffice's own choice there wavers by a quarter of a centimetre: 96 % of 1,875 such ties
/// measured go so.
pub(crate) const ACROSS_TIE: f64 = 0.3 / 2.54;

/// Lengths closer than this are equal.
const EPS: f64 = 1.0e-9;

/// The kinds of connector whose whole-shape ends LibreOffice places by a rule of its own: `standard` and `curve` share one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Standard,
    Lines,
    Line,
}

/// One of the four standard glue points of a shape, on the page (y up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spot {
    pub at: P,
    /// LibreOffice's number for it: 0 up, 1 right, 2 down, 3 left on the page.
    pub id: u8,
    /// Its ways out, unit vectors on page axes: one, or two for a point on an exact diagonal of its shape.
    pub ways: [Option<P>; 2],
}

/// A shape an end is glued to: its box on the page (lower left, upper right) and its standard points.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Target {
    pub lo: P,
    pub hi: P,
    pub spots: Vec<Spot>,
}

/// What the other end of a connector is, when one end is glued to the whole of a shape and the other is not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Other {
    /// Glued to a glue point: where it is, the way it leaves its shape (a page axis), and that shape's box.
    Glued { at: P, way: P, lo: P, hi: P },
    /// Not glued.
    Free(P),
}

/// A route of a standard connector and how good it is: whether it is a route across a gap too narrow for one (LibreOffice goes round instead), whether it passes near a shape,
/// its length counted with the penalties of a bend and of a leg that leaves a shape by too little, and the legs that leave the first shape and reach the second (for a tie
/// of two routes across).
#[derive(Clone, Copy, Debug)]
struct Route {
    narrow: bool,
    near: bool,
    cost: f64,
    ends: f64,
    across: Option<bool>,
}

impl Target {
    /// A shape's target from its four standard points on the page and the corners of its frame there: each point leaves along the page axis nearest the way from the middle of the
    /// four to it. The box is the box of the four points when they stand square to the page (a shape square to the page, and an outline, whose points the `.odg` reader puts on
    /// the box of what it draws), and the box of the frame's corners when they do not (a turned frame). `None` for points or corners that are not numbers.
    pub(crate) fn of(points: [P; 4], corners: [P; 4]) -> Option<Target> {
        if !points.iter().chain(corners.iter()).all(|p| finite(*p)) {
            return None;
        }
        let middle = (points.iter().map(|p| p.0).sum::<f64>() / 4.0, points.iter().map(|p| p.1).sum::<f64>() / 4.0);
        // LibreOffice numbers a point by the side of the frame it is on, before the turn: each way from the middle is turned back by the frame's turn, short of a quarter
        // turn (the frame's own axis on the page, `corners[1]` from `corners[0]`), so that a point of a frame turned 45 degrees, on an exact diagonal, has the number
        // of its side and no other point's.
        let axis = sub(corners[1], corners[0]);
        let turn = if axis.0.hypot(axis.1) > EPS { axis.1.atan2(axis.0).rem_euclid(std::f64::consts::FRAC_PI_2) } else { 0.0 };
        let (s, c) = turn.sin_cos();
        let mut spots = Vec::with_capacity(4);
        for at in points {
            let v = sub(at, middle);
            let ways = axes_of(v);
            let first = ways[0]?;
            let unturned = (v.0 * c + v.1 * s, -v.0 * s + v.1 * c);
            let id = axes_of(unturned)[0].map_or(id_of(first), id_of);
            spots.push(Spot { at, id, ways });
        }
        // Square to the page: the points that leave up and down share an x, and those that leave across share a y.
        let near = |a: f64, b: f64| (a - b).abs() <= 1.0e-6 * (1.0 + a.abs().max(b.abs()));
        let single = |upright: bool| -> Vec<&Spot> {
            spots.iter().filter(|s| s.ways[1].is_none() && s.ways[0].is_some_and(|w| (w.1.abs() > 0.5) == upright)).collect()
        };
        let (upright, across) = (single(true), single(false));
        let square = matches!((upright.as_slice(), across.as_slice()), ([a, b], [c, d]) if near(a.at.0, b.at.0) && near(c.at.1, d.at.1));
        let of = |ps: &[P]| {
            let lo = ps.iter().fold((f64::INFINITY, f64::INFINITY), |m, p| (m.0.min(p.0), m.1.min(p.1)));
            let hi = ps.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |m, p| (m.0.max(p.0), m.1.max(p.1)));
            (lo, hi)
        };
        let (lo, hi) = if square { of(&points) } else { of(&corners) };
        Some(Target { lo, hi, spots })
    }

    fn middle(&self) -> P {
        ((self.lo.0 + self.hi.0) / 2.0, (self.lo.1 + self.hi.1) / 2.0)
    }
}

fn along(a: P, way: P, k: f64) -> P {
    (a.0 + way.0 * k, a.1 + way.1 * k)
}

fn manhattan(a: P, b: P) -> f64 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn finite(p: P) -> bool {
    p.0.is_finite() && p.1.is_finite()
}

/// The page axis nearest a direction, and the other one too when it is as near (an exact diagonal); none for no direction.
pub(crate) fn axes_of(v: P) -> [Option<P>; 2] {
    let (ax, ay) = (v.0.abs(), v.1.abs());
    if !finite(v) || ax + ay <= EPS {
        return [None, None];
    }
    let across = (v.0.signum(), 0.0);
    let upright = (0.0, v.1.signum());
    // Halved, so that the sum of two large parts is no infinity: a direction of parts past half the largest number would otherwise be a diagonal; halving is exact, so
    // the test is the same as `|ax - ay| <= EPS (ax + ay).max(1)` wherever that sum is a number.
    if (ax - ay).abs() * 0.5 <= EPS * (ax * 0.5 + ay * 0.5).max(0.5) {
        [Some(across), Some(upright)]
    } else if ax > ay {
        [Some(across), None]
    } else {
        [Some(upright), None]
    }
}

/// LibreOffice's number for a point that leaves its shape `way`: 0 up, 1 right, 2 down, 3 left.
pub(crate) fn id_of(way: P) -> u8 {
    if way.1 > 0.5 {
        0
    } else if way.0 > 0.5 {
        1
    } else if way.1 < -0.5 {
        2
    } else {
        3
    }
}

/// How far a box reaches along a page axis `way`.
fn reach(lo: P, hi: P, way: P) -> f64 {
    (lo.0 * way.0).max(hi.0 * way.0) + (lo.1 * way.1).max(hi.1 * way.1)
}

/// Whether the axis-aligned segment `p`-`q` touches the box `lo`-`hi` grown by `m`.
fn touches(p: P, q: P, lo: P, hi: P, m: f64) -> bool {
    p.0.min(q.0) <= hi.0 + m + EPS && p.0.max(q.0) >= lo.0 - m - EPS && p.1.min(q.1) <= hi.1 + m + EPS && p.1.max(q.1) >= lo.1 - m - EPS
}

/// LibreOffice's right-angled route from `pa` leaving shape `a` by `wa` to `pb` reached against `wb` on shape `b`, and its quality; `None` for a route that goes round in more
/// legs (never the one LibreOffice takes when a simpler one is there).
fn route(pa: P, wa: P, a: (P, P), pb: P, wb: P, b: (P, P)) -> Option<Route> {
    let d = sub(pb, pa);
    let (points, narrow, mut penalty): (Vec<P>, bool, f64) = if dot(wa, wb) < -0.5 {
        // Facing each other: out to the middle of the gap between the boxes, across, and in.
        let a_edge = reach(a.0, a.1, wa);
        let b_edge = -reach(b.0, b.1, (-wa.0, -wa.1));
        let gap = b_edge - a_edge;
        if gap <= 0.0 || dot(d, wa) <= 0.0 {
            return None;
        }
        let mid = along(pa, wa, (a_edge + b_edge) / 2.0 - dot(pa, wa));
        let lateral = sub(pb, along(pa, wa, dot(d, wa)));
        (vec![pa, mid, (mid.0 + lateral.0, mid.1 + lateral.1), pb], gap < 2.0 * ESCAPE - EPS, 0.0)
    } else if dot(wa, wb).abs() < 0.5 {
        // At right angles: one bend.
        let g = dot(d, wa);
        let corner = along(pa, wa, g);
        let h = dot(sub(corner, pb), wb);
        if g <= 0.0 || h <= 0.0 {
            return None;
        }
        let short = g < ESCAPE - EPS || h < ESCAPE - EPS;
        (vec![pa, corner, pb], false, BEND_PENALTY + if short { SHORT_PENALTY } else { 0.0 })
    } else {
        // The same way: out past both boxes, across and back.
        let s = reach(a.0, a.1, wa).max(reach(b.0, b.1, wa)) + STUB;
        (vec![pa, along(pa, wa, s - dot(pa, wa)), along(pb, wa, s - dot(pb, wa)), pb], false, 0.0)
    };
    let legs: Vec<(P, P, f64)> =
        points.windows(2).filter_map(|w| Some((*w.first()?, *w.get(1)?))).map(|(p, q)| (p, q, manhattan(p, q))).filter(|l| l.2 > EPS).collect();
    let (first, last) = (legs.first()?, legs.last()?);
    let n = legs.len();
    // A route round both shapes leaves each by its stub; one of a shape that reaches past the other's box by less is short too, and costs the same as a short bend.
    if dot(wa, wb) > 0.5 && (first.2 < ESCAPE - EPS || last.2 < ESCAPE - EPS) {
        penalty += SHORT_PENALTY;
    }
    let near = legs
        .iter()
        .enumerate()
        .any(|(i, (p, q, _))| (i != 0 && touches(*p, *q, a.0, a.1, MARGIN)) || (i + 1 != n && touches(*p, *q, b.0, b.1, MARGIN)));
    let length: f64 = legs.iter().map(|l| l.2).sum();
    let across = (dot(wa, wb) < -0.5 && n == 3).then_some(wa.0.abs() > 0.5);
    Some(Route { narrow, near, cost: length + penalty, ends: first.2 + if n > 1 { last.2 } else { 0.0 }, across })
}

/// The order of two routes: one that is not across too narrow a gap, then one that keeps away from the shapes, then the cheaper; `None` when they are as good.
fn better(x: &Route, y: &Route) -> Option<bool> {
    if x.narrow != y.narrow {
        return Some(!x.narrow);
    }
    if x.near != y.near {
        return Some(!x.near);
    }
    if (x.cost - y.cost).abs() > EPS * (1.0 + x.cost.abs()) {
        return Some(x.cost < y.cost);
    }
    None
}

/// The best route between a spot of each of two shapes (each spot with each of its ways), as `(route, index of a's spot, index of b's spot)`.
fn best_standard(a: &Target, b: &[(Spot, (P, P))]) -> Option<(usize, usize)> {
    // Every pair's best route over the ways of its points, in LibreOffice's order of the numbers.
    let mut pairs: Vec<(Route, usize, usize, u16)> = Vec::new();
    for (i, sa) in a.spots.iter().enumerate() {
        for (j, (sb, bbox)) in b.iter().enumerate() {
            let mut best: Option<Route> = None;
            for wa in sa.ways.iter().flatten() {
                for wb in sb.ways.iter().flatten() {
                    if let Some(r) = route(sa.at, *wa, (a.lo, a.hi), sb.at, *wb, *bbox)
                        && best.as_ref().is_none_or(|old| better(&r, old) == Some(true))
                    {
                        best = Some(r);
                    }
                }
            }
            if let Some(r) = best {
                pairs.push((r, i, j, u16::from(sa.id) * 4 + u16::from(sb.id)));
            }
        }
    }
    let mut winner: Option<&(Route, usize, usize, u16)> = None;
    for p in &pairs {
        let wins = match winner {
            None => true,
            Some(w) => better(&p.0, &w.0).unwrap_or(p.3 < w.3),
        };
        if wins {
            winner = Some(p);
        }
    }
    let w = winner?;
    // A tie of a route across beside one up or down (shapes whose widths add up to their heights).
    if w.0.across.is_some() {
        let tied: Vec<&(Route, usize, usize, u16)> = pairs.iter().filter(|p| p.0.across.is_some() && better(&p.0, &w.0).is_none()).collect();
        let pick = |across: bool| tied.iter().filter(|p| p.0.across == Some(across)).min_by_key(|p| p.3).copied();
        if let (Some(h), Some(v)) = (pick(true), pick(false)) {
            let chosen = if h.0.ends > v.0.ends + ACROSS_TIE { h } else { v };
            return Some((chosen.1, chosen.2));
        }
    }
    Some((w.1, w.2))
}

/// The point of `spot` a three-line connector's middle leg starts from, for each of its ways: 0.51 cm out.
fn stubs(spot: &Spot) -> impl Iterator<Item = P> + '_ {
    spot.ways.iter().flatten().map(|w| along(spot.at, *w, STUB))
}

/// The `.odg` glue rule for a connector glued to the whole of two shapes, `a` at its start and `b` at its end: the place of each end, on the page.
///
/// Run over every measured case, it agrees with LibreOffice 26.8.2.2 on 9,130 of 9,166 standard and curved connectors (the 36 others are ties between
/// two squares, [`ACROSS_TIE`]), 3,318 of 3,318 straight and 3,306 of 3,318 three-line ones (12 between two squares near each other), 42 of 42 to
/// turned, elliptic and custom shapes, and 1,801 of 1,875 of the ties.
pub(crate) fn pair(kind: Kind, a: &Target, b: &Target) -> Option<(P, P)> {
    let (i, j) = match kind {
        Kind::Standard => {
            let bs: Vec<(Spot, (P, P))> = b.spots.iter().map(|s| (*s, (b.lo, b.hi))).collect();
            best_standard(a, &bs)?
        }
        Kind::Line | Kind::Lines => {
            let middle = b.middle();
            let mut best: Option<(f64, u16, usize, usize)> = None;
            for (i, sa) in a.spots.iter().enumerate() {
                for (j, sb) in b.spots.iter().enumerate() {
                    let cost = if kind == Kind::Line {
                        manhattan(sa.at, middle) + manhattan(sb.at, sa.at)
                    } else {
                        stubs(sa).flat_map(|pa| stubs(sb).map(move |pb| manhattan(pa, middle) + manhattan(pb, pa))).fold(f64::INFINITY, f64::min)
                    };
                    let order = u16::from(sa.id) * 4 + u16::from(sb.id);
                    let wins = cost.is_finite()
                        && best
                            .is_none_or(|(c, o, _, _)| cost < c - EPS * (1.0 + c.abs()) || ((cost - c).abs() <= EPS * (1.0 + c.abs()) && order < o));
                    if wins {
                        best = Some((cost, order, i, j));
                    }
                }
            }
            let (_, _, i, j) = best?;
            (i, j)
        }
    };
    Some((a.spots.get(i)?.at, b.spots.get(j)?.at))
}

/// The `.odg` glue rule for a connector glued to the whole of `a` at one end and not at the other (`other`): the place of the end on `a`.
///
/// Run over every measured case, it agrees with LibreOffice 26.8.2.2 on 28 of 28 connectors of each kind with the other end free; with it glued to a
/// point, on 28 of 28 straight and three-line ones and 64 of 66 standard and curved ones. The two, one drawing each, have a point that faces away
/// from the shape, which LibreOffice reaches by a route round the shape that no rule here makes.
pub(crate) fn toward(kind: Kind, a: &Target, other: Other) -> Option<P> {
    let index = match (kind, other) {
        (Kind::Standard, Other::Glued { at, way, lo, hi }) => {
            let spot = Spot { at, id: id_of(way), ways: [Some(way), None] };
            best_standard(a, &[(spot, (lo, hi))])?.0
        }
        (Kind::Standard, Other::Free(p)) => nearest(a, |s| {
            let beyond = s.ways.iter().flatten().any(|w| dot(sub(p, s.at), *w) >= ESCAPE - EPS);
            (u8::from(!beyond), manhattan(s.at, p))
        })?,
        (Kind::Line, Other::Glued { at: p, .. } | Other::Free(p)) => nearest(a, |s| (0, manhattan(s.at, p)))?,
        (Kind::Lines, Other::Glued { at, way, .. }) => {
            let p = along(at, way, STUB);
            nearest(a, |s| (0, stubs(s).map(|q| manhattan(q, p)).fold(f64::INFINITY, f64::min)))?
        }
        (Kind::Lines, Other::Free(p)) => nearest(a, |s| (0, stubs(s).map(|q| manhattan(q, p)).fold(f64::INFINITY, f64::min)))?,
    };
    Some(a.spots.get(index)?.at)
}

/// The spot of `a` with the least `(class, cost)`, the lower number of equals winning.
fn nearest(a: &Target, cost: impl Fn(&Spot) -> (u8, f64)) -> Option<usize> {
    let mut best: Option<(u8, f64, u8, usize)> = None;
    for (i, s) in a.spots.iter().enumerate() {
        let (class, c) = cost(s);
        if !c.is_finite() {
            continue;
        }
        let wins = best.is_none_or(|(bc, b, id, _)| {
            class < bc || (class == bc && (c < b - EPS * (1.0 + b.abs()) || ((c - b).abs() <= EPS * (1.0 + b.abs()) && s.id < id)))
        });
        if wins {
            best = Some((class, c, s.id, i));
        }
    }
    best.map(|(_, _, _, i)| i)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/odg_glue/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/connect/odg_glue/kani_proofs.rs"]
mod kani_proofs;
