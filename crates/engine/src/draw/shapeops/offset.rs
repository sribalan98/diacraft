//! Offset's sides (SHAPEOPS-OFFSET; `docs/commands/draw.md` "Offset and Fit Curve"): the paths a distance from a path, on each side of
//! it.
//!
//! `craft_pathops::try_offset_path` grows or shrinks a closed path (the outer and inner paths of R38, an inner side that vanishes not made), mitring
//! corners up to [`MITRE_LIMIT`]. `try_outline_stroke` gives the ring a butt-capped stroke covers round an open path, cut at its two caps into the
//! two sides, or refused in words when it has no such caps. Neither takes a precision, so the work is done at [`SCALE`] times the size.
//! [`Meter`] gives each library call of a command its share of one `MAX_SWEEP_WORK`, in proportion to its segments, and the same share of
//! `Limits::crossings`. Each section gives its outer or left sides as one shape and its inner or right sides as another.

use craft_geom::{FillRule, PathData};
use craft_pathops::{Cap, Join, Limits, MAX_SWEEP_WORK, try_normalize, try_offset_path, try_outline_stroke, with_limits};
use kurbo::{BezPath, PathEl, Point, Shape as _, Vec2};

use super::rows::{Edge, Loop, rings_of};
use super::runs::{Run, Seg, runs_of, runs_path};
use super::{MIN_AREA, ops};
use crate::draw::Problem;

/// The limit past which a mitre is bevelled: kurbo's, the ratio of the mitre's length to the stroke's width. A corner of interior angle `a` has a mitre that long as
/// `1 / sin (a / 2)`, so the tip is at `distance / sin (a / 2)` from the corner, and with a limit of 4 a corner sharper than about 29 degrees is bevelled.
pub(super) const MITRE_LIMIT: f64 = 4.0;

/// How much bigger than the shape the library works: the refit precision of the two calls is 0.01 and cannot be changed, which at this scale is 1E-5 (R46 asks for 1E-4).
pub(super) const SCALE: f64 = 1000.0;

/// The most the library's sweep may be asked to do for the calls of one command: its own limit for one call.
const WORK: u64 = MAX_SWEEP_WORK;

/// The least a call is given of the work, whatever its share: about 4 ms of the sweep and 700 crossings of two lines, so that a small call among very big ones is not refused for
/// being a small part of the whole, and no share is left at nothing. The calls that have the floor are the ones under a 1,500th of the segments of the command.
const LEAST_SHARE: u64 = 1 << 16;

/// The most places where the outline of the stroke round an open path may cross itself: 65,536. A path whose stroke crosses itself more than that is no path that has two sides
/// (a path that crosses itself has none, and is refused in words after its outline is made, which for a star of 2,000 vertices took 17 s), and a polyline of thirty thousand
/// sharp bends, whose stroke crosses itself twice at each, is under it. The library counts the places before it sweeps.
const OPEN_CROSSINGS: u64 = 1 << 16;

/// The runs on each side of a section: the outer or left ones, the inner or right ones.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Sides {
    pub first: Vec<Run>,
    pub second: Vec<Run>,
}

/// How the library's work for a command is shared among its calls: each call is given [`WORK`] in proportion to the segments it is given, out of the segments
/// of every call of the command together.
#[derive(Clone, Copy, Debug)]
pub(super) struct Meter {
    /// The segments of every call of the command, together: a closed section is three calls (the fill is made of its rings, then grown, then shrunk) and an open run is one.
    weight: u64,
}

impl Meter {
    /// The meter of a command whose sections are these, each a list of runs.
    pub(super) fn of<'a>(sections: impl Iterator<Item = &'a [Run]>) -> Meter {
        let mut weight = 0_u64;
        for runs in sections {
            for run in runs.iter().filter(|r| !r.segs.is_empty()) {
                let calls = if run.closed() { 3 } else { 1 };
                weight = weight.saturating_add((run.segs.len() as u64).saturating_mul(calls));
            }
        }
        Meter { weight }
    }

    /// The limits for a call that is given `segments` segments: the library's defaults, with this call's share of the sweep work and the same share of the crossings.
    fn limits(&self, segments: usize) -> Limits {
        let share = u128::from(WORK) * segments as u128 / u128::from(self.weight.max(1));
        ops::sweep_limits(u64::try_from(share).unwrap_or(u64::MAX).clamp(LEAST_SHARE, WORK))
    }
}

/// The sides of the runs of one section, `distance` away, the library's work shared as `meter` says.
pub(super) fn sides(runs: &[Run], distance: f64, meter: &Meter) -> Result<Sides, Problem> {
    let scaled: Vec<Run> = runs.iter().filter(|r| !r.segs.is_empty()).map(|r| r.scaled(SCALE)).collect();
    let d = distance * SCALE;
    let mut out = Sides::default();
    let closed: Vec<Run> = scaled.iter().filter(|r| r.closed()).cloned().collect();
    if !closed.is_empty() {
        // The rings are one fill by the odd-crossings rule (a ring inside another is a hole, whichever way it runs, and the middle of a pentagram drawn in one ring
        // is one), and the library's offset reads the non-zero rule: the fill is made of boundaries that run the way each needs first, for one ring as for several.
        let segments = closed.iter().fold(0_usize, |sum, r| sum.saturating_add(r.segs.len()));
        let limits = meter.limits(segments);
        let fill = PathData::from_bezpath(&runs_path(&closed));
        crate::tally::draw::sweep_called();
        let ring = with_limits(limits, || try_normalize(&fill, FillRule::EvenOdd)).map_err(ops::refusal)?;
        crate::tally::draw::sweep_called();
        let outer = with_limits(limits, || try_offset_path(&ring, d, Join::Miter, MITRE_LIMIT)).map_err(ops::refusal)?;
        crate::tally::draw::sweep_called();
        let inner = with_limits(limits, || try_offset_path(&ring, -d, Join::Miter, MITRE_LIMIT)).map_err(ops::refusal)?;
        out.first.extend(kept(&outer.to_bezpath()));
        out.second.extend(kept(&inner.to_bezpath()));
    }
    for run in scaled.iter().filter(|r| !r.closed()) {
        let (left, right) = open_sides(run, d, meter)?;
        out.first.push(left);
        out.second.push(right);
    }
    for run in out.first.iter_mut().chain(out.second.iter_mut()) {
        *run = run.scaled(1.0 / SCALE);
    }
    Ok(out)
}

/// The closed runs of a result that are more than a sliver, as the library drew them.
fn kept(path: &BezPath) -> Vec<Run> {
    runs_of(path).into_iter().filter(|run| !run.closed() || run.path().area().abs() * (1.0 / (SCALE * SCALE)) >= MIN_AREA).collect()
}

/// The unit direction a path leaves its start in and arrives at its end in, `None` for a path that goes nowhere. (A run's path has lines and cubics only.)
fn end_directions(path: &BezPath) -> Option<(Vec2, Vec2)> {
    let els = path.elements();
    let start = match els.first()? {
        PathEl::MoveTo(p) => *p,
        _ => return None,
    };
    let unit = |candidates: &[Vec2]| candidates.iter().find(|v| v.hypot() > 0.0 && v.is_finite()).map(|v| *v / v.hypot());
    let first = match els.get(1)? {
        PathEl::LineTo(p) => unit(&[*p - start]),
        PathEl::CurveTo(a, b, p) => unit(&[*a - start, *b - start, *p - start]),
        _ => None,
    }?;
    let before = match els.get(els.len().checked_sub(2)?)? {
        PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => *p,
        PathEl::ClosePath => return None,
    };
    let last = match els.last()? {
        PathEl::LineTo(p) => unit(&[*p - before]),
        PathEl::CurveTo(a, b, p) => unit(&[*p - *b, *p - *a, *p - before]),
        _ => None,
    }?;
    Some((first, last))
}

/// The node of the ring nearest `at`, if it is within `tol` of it.
fn node_at(ring: &Loop, at: Point, tol: f64) -> Option<usize> {
    let (k, nearest) = ring.nodes.iter().enumerate().map(|(k, node)| (k, node.p.distance(at))).min_by(|a, b| a.1.total_cmp(&b.1))?;
    (nearest <= tol).then_some(k)
}

/// The edges from node `from` to node `to`, walked forward or back round the ring, as the segments of a path from one to the other. `None` when the walk meets one of
/// `avoid` first, or does not come to `to`.
fn walk(ring: &Loop, from: usize, to: usize, forward: bool, avoid: [usize; 2]) -> Option<Run> {
    let n = ring.nodes.len();
    let mut segs = Vec::new();
    let mut at = from;
    for _ in 0..n {
        if at == to {
            return Some(Run { start: ring.nodes.get(from)?.p, segs });
        }
        let next = if forward { (at + 1) % n } else { (at + n - 1) % n };
        // The edge between `at` and `next` is the one the earlier of them holds.
        let edge = ring.nodes.get(if forward { at } else { next })?.out;
        let end = ring.nodes.get(next)?.p;
        segs.push(match (edge, forward) {
            (Edge::Line, _) => Seg::Line(end),
            (Edge::Cubic(a, b), true) => Seg::Cubic(a, b, end),
            (Edge::Cubic(a, b), false) => Seg::Cubic(b, a, end),
        });
        at = next;
        if avoid.contains(&at) && at != to {
            return None;
        }
    }
    None
}

fn cannot_cut(why: &str) -> Problem {
    Problem::failed(format!(
        "Offset cannot make the two sides of a path that {why}: the outline of its stroke has no caps to cut it at (the path crosses itself, or bends so hard that its sides meet)"
    ))
}

/// The two sides of one open run, `d` away on its left and right (in the library's frame): the stroke's ring cut at its caps.
fn open_sides(run: &Run, d: f64, meter: &Meter) -> Result<(Run, Run), Problem> {
    let path = run.path();
    let limits = meter.limits(run.segs.len());
    let limits = limits.with_crossings(limits.crossings.min(OPEN_CROSSINGS));
    let spine = PathData::from_bezpath(&path);
    crate::tally::draw::sweep_called();
    let ring = with_limits(limits, || try_outline_stroke(&spine, 2.0 * d, Cap::Butt, Join::Miter, MITRE_LIMIT)).map_err(ops::refusal)?;
    let mut rings = rings_of(&ring.to_bezpath());
    let (Some(ring), true) = (rings.pop(), rings.is_empty()) else { return Err(cannot_cut("crosses itself or doubles back on itself")) };
    let (first, last) = end_directions(&path).ok_or_else(|| cannot_cut("goes nowhere"))?;
    let left = |v: Vec2| Vec2::new(-v.y, v.x);
    let (start, end) = (run.start, run.end());
    let tol = (d * 1.0e-3).max(1.0e-3);
    let corner = |at: Point| node_at(&ring, at, tol);
    let (Some(a0), Some(b0), Some(a1), Some(b1)) =
        (corner(start + left(first) * d), corner(start - left(first) * d), corner(end + left(last) * d), corner(end - left(last) * d))
    else {
        return Err(cannot_cut("bends so hard that its two sides meet"));
    };
    cut_at_caps(&ring, [a0, b0, a1, b1])
}

/// The ring cut at its caps: the nodes at the left and right points of the start (`a0`, `b0`) and of the end (`a1`, `b1`). The ring runs one way round, the start cap being
/// `a0` then `b0` (an anticlockwise ring, which is what the library gives) or `b0` then `a0`, and each cap is one straight edge between the two nodes of its end. The left
/// side is the ring from `a0` to `a1` away from the caps, the right side from `b0` to `b1`.
fn cut_at_caps(ring: &Loop, [a0, b0, a1, b1]: [usize; 4]) -> Result<(Run, Run), Problem> {
    let n = ring.nodes.len();
    if [a0, b0, a1, b1].iter().enumerate().any(|(i, k)| [a0, b0, a1, b1].iter().skip(i + 1).any(|other| other == k)) {
        return Err(cannot_cut("is shorter than the distance is wide"));
    }
    // Whether the edge that leaves node `from` is a straight one.
    let straight = |from: usize| ring.nodes.get(from).is_some_and(|node| node.out == Edge::Line);
    let (left_run, right_run) = if b0 == (a0 + 1) % n {
        // A0 to B0 is the start cap: the left side is back from A0, the right forward from B0.
        if !(straight(a0) && b1 == (a1 + n - 1) % n && straight(b1)) {
            return Err(cannot_cut("is capped by anything but straight edges"));
        }
        (walk(ring, a0, a1, false, [b0, b1]), walk(ring, b0, b1, true, [a0, a1]))
    } else if a0 == (b0 + 1) % n {
        if !(straight(b0) && a1 == (b1 + n - 1) % n && straight(a1)) {
            return Err(cannot_cut("is capped by anything but straight edges"));
        }
        (walk(ring, a0, a1, true, [b0, b1]), walk(ring, b0, b1, false, [a0, a1]))
    } else {
        return Err(cannot_cut("has caps that do not meet its sides"));
    };
    match (left_run, right_run) {
        // The four nodes are four, so each walk is a step at least.
        (Some(l), Some(r)) => Ok((l, r)),
        _ => Err(cannot_cut("has sides that run into each other")),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/offset/tests.rs"]
mod tests;
