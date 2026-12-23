//! Shapes as lists of operations in `f64`: the builders that turn the rectangles, ellipses and arcs of EMF and WMF into lines and cubic
//! curves (the classic 4/3·tan(Δ/4) approximation, at most 90° a piece). Coordinates are logical units until a transform moves them.
//!
//! Adapted from DeckCraft's `crates/metafile/src/geom.rs` (see `docs/provenance.md`): the shape builders are the same; `Op` here is
//! also what a path under construction is made of, and the helpers for transforming and flattening it are new.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::xf::Xf;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Op {
    M(P),
    L(P),
    C(P, P, P),
    Z,
}

/// Which shape an ARC, CHORD or PIE record draws.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArcKind {
    Arc,
    Chord,
    Pie,
}

pub(crate) type P = [f64; 2];

pub(crate) fn rect(l: f64, t: f64, r: f64, b: f64) -> Vec<Op> {
    vec![Op::M([l, t]), Op::L([r, t]), Op::L([r, b]), Op::L([l, b]), Op::Z]
}

/// Corner radii are half the corner ellipse size, clamped so the corners never overlap.
pub(crate) fn round_rect(l: f64, t: f64, r: f64, b: f64, ew: f64, eh: f64) -> Vec<Op> {
    // Reversed corners describe the same rectangle.
    let (l, r) = (l.min(r), l.max(r));
    let (t, b) = (t.min(b), t.max(b));
    let rx = (ew / 2.0).abs().min((r - l) / 2.0);
    let ry = (eh / 2.0).abs().min((b - t) / 2.0);
    let mut ops = vec![Op::M([l + rx, t]), Op::L([r - rx, t])];
    ops.extend(arc(r - rx, t + ry, rx, ry, -FRAC_PI_2, FRAC_PI_2));
    ops.push(Op::L([r, b - ry]));
    ops.extend(arc(r - rx, b - ry, rx, ry, 0.0, FRAC_PI_2));
    ops.push(Op::L([l + rx, b]));
    ops.extend(arc(l + rx, b - ry, rx, ry, FRAC_PI_2, FRAC_PI_2));
    ops.push(Op::L([l, t + ry]));
    ops.extend(arc(l + rx, t + ry, rx, ry, PI, FRAC_PI_2));
    ops.push(Op::Z);
    ops
}

pub(crate) fn ellipse(l: f64, t: f64, r: f64, b: f64) -> Vec<Op> {
    let (cx, cy, rx, ry) = center(l, t, r, b);
    let mut ops = vec![Op::M([cx + rx, cy])];
    ops.extend(arc(cx, cy, rx, ry, 0.0, TAU));
    ops.push(Op::Z);
    ops
}

/// ARC, CHORD and PIE: the arc runs counter-clockwise on screen from the start point to the end point.
pub(crate) fn arc_shape(l: f64, t: f64, r: f64, b: f64, s: P, e: P, kind: ArcKind) -> Vec<Op> {
    let (cx, cy, rx, ry) = center(l, t, r, b);
    let ang = |p: P| ((p[1] - cy) / ry.max(f64::MIN_POSITIVE)).atan2((p[0] - cx) / rx.max(f64::MIN_POSITIVE));
    let (a0, a1) = (ang(s), ang(e));
    let mut d = (a0 - a1).rem_euclid(TAU);
    if d < 1e-12 {
        d = TAU;
    }
    let sweep = -d;
    let start = [cx + rx * a0.cos(), cy + ry * a0.sin()];
    let mut ops = if kind == ArcKind::Pie { vec![Op::M([cx, cy]), Op::L(start)] } else { vec![Op::M(start)] };
    ops.extend(arc(cx, cy, rx, ry, a0, sweep));
    match kind {
        ArcKind::Arc => {}
        ArcKind::Chord => ops.push(Op::Z),
        ArcKind::Pie => ops.extend([Op::L([cx, cy]), Op::Z]),
    }
    ops
}

fn center(l: f64, t: f64, r: f64, b: f64) -> (f64, f64, f64, f64) {
    ((l + r) / 2.0, (t + b) / 2.0, (r - l).abs() / 2.0, (b - t).abs() / 2.0)
}

/// Cubic pieces along an ellipse from parameter `a0` over signed `sweep` radians. The current point must already be at
/// `(cx + rx cos a0, cy + ry sin a0)`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the sweep is at most one turn, so its pieces number 1 to 8 and both counts are exact in f64"
)]
fn arc(cx: f64, cy: f64, rx: f64, ry: f64, a0: f64, sweep: f64) -> Vec<Op> {
    let n = ((sweep.abs() / FRAC_PI_2).ceil() as usize).clamp(1, 8);
    let step = sweep / n as f64;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let pt = |t: f64| [cx + rx * t.cos(), cy + ry * t.sin()];
    let mut ops = Vec::with_capacity(n);
    for i in 0..n {
        let t0 = a0 + step * i as f64;
        let t1 = t0 + step;
        let (p0, p3) = (pt(t0), pt(t1));
        let c1 = [p0[0] - k * rx * t0.sin(), p0[1] + k * ry * t0.cos()];
        let c2 = [p3[0] + k * rx * t1.sin(), p3[1] - k * ry * t1.cos()];
        ops.push(Op::C(c1, c2, p3));
    }
    ops
}

/// Consecutive subpaths: `counts[i]` points each, taken in order from `pts`. Counts that run past the point list are cut short.
pub(crate) fn subpaths(pts: &[P], counts: &[usize], close: bool) -> Vec<Op> {
    let mut ops = Vec::with_capacity(pts.len() + counts.len());
    let mut at = 0usize;
    for &c in counts {
        let end = at.saturating_add(c).min(pts.len());
        let Some((first, rest)) = pts.get(at..end).and_then(|s| s.split_first()) else {
            at = end;
            continue;
        };
        ops.push(Op::M(*first));
        ops.extend(rest.iter().map(|p| Op::L(*p)));
        if close {
            ops.push(Op::Z);
        }
        at = end;
    }
    ops
}

/// A polyline or polygon through `pts`.
pub(crate) fn poly(pts: &[P], close: bool) -> Vec<Op> {
    subpaths(pts, &[pts.len()], close)
}

/// The ops moved by `xf`.
pub(crate) fn transformed(ops: &[Op], xf: &Xf) -> Vec<Op> {
    ops.iter()
        .map(|op| match *op {
            Op::M(p) => Op::M(xf.apply(p)),
            Op::L(p) => Op::L(xf.apply(p)),
            Op::C(a, b, c) => Op::C(xf.apply(a), xf.apply(b), xf.apply(c)),
            Op::Z => Op::Z,
        })
        .collect()
}

/// How many points the ops hold (a cubic has three).
pub(crate) fn point_count(ops: &[Op]) -> u64 {
    ops.iter()
        .map(|op| match op {
            Op::M(_) | Op::L(_) => 1,
            Op::C(..) => 3,
            Op::Z => 0,
        })
        .sum()
}
