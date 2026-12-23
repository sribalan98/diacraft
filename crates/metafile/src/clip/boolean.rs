//! Region combinations that putting paths together cannot make: the path library makes them, each side filled by its own rule.
//! The ways without it, in [`super::combine`], hold only for a side that fills the same by either rule.

use craft_geom::{FillRule, PathData};
use craft_pathops::{BoolOp, DEFAULT_PRECISION, Limits, MAX_SWEEP_WORK, PathOpsError, try_boolean, with_limits};
use kurbo::{BezPath, PathEl, Point, QuadBez};

use super::{ClipError, RPart, clamp, path_points};
use crate::limits::{Budget, MAX_CLIP_POINTS};
use crate::model::{ClipPart, Path, Seg};

/// The work one sweep of a combination may take, in the path library's units: a floor, and so many for each point of its two sides.
const SWEEP_FLOOR: u64 = 1 << 12;
const SWEEP_A_POINT: u64 = 64;
/// One combination is up to four sweeps of the path library, each held to the same limit: one of both sides together and, when their
/// windings do not add up, one of each side and one more of both (`craft_pathops::try_boolean`).
const SWEEPS_A_COMBINATION: u64 = 4;
/// The places where straight segments cross that a sweep may find, one for so many units of its work.
const WORK_A_CROSSING: u64 = 16;

/// Whether `part` fills the same by either rule because it is a rectangle or one convex ring. A ring with curves is one when the polygon
/// through all its points, the control points too, is.
pub(super) fn is_simple(part: &RPart) -> bool {
    part.rect.is_some() || is_convex_ring(&part.part.path)
}

fn is_convex_ring(path: &Path) -> bool {
    let wide = |p: [f32; 2]| [f64::from(p[0]), f64::from(p[1])];
    let mut points: Vec<[f64; 2]> = Vec::with_capacity(path.segs.len());
    for (i, seg) in path.segs.iter().enumerate() {
        match *seg {
            Seg::Move(p) if i == 0 => points.push(wide(p)),
            Seg::Line(p) => points.push(wide(p)),
            Seg::Cubic(a, b, c) => points.extend([wide(a), wide(b), wide(c)]),
            Seg::Close if i + 1 == path.segs.len() => {}
            _ => return false,
        }
    }
    points.dedup();
    if points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    let edges: Vec<[f64; 2]> = points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| [b[0] - a[0], b[1] - a[1]]).collect();
    let (mut way, mut turned, mut all) = (0.0f64, 0.0f64, 0.0f64);
    for (u, v) in edges.iter().zip(edges.iter().cycle().skip(1)) {
        let angle = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        // Rounding to 32 bits makes a straight run turn a hair either way.
        if angle.abs() > 1e-3 {
            if angle * way < 0.0 {
                return false;
            }
            way = angle.signum();
        }
        turned += angle;
        all += angle.abs();
    }
    // A ring that goes round twice, as a star's does, turns one way all along and still crosses itself. So does one with a loop the other
    // way, however gentle each turn of the loop: the turns against the ring's own way are bounded together.
    turned.abs() < std::f64::consts::TAU + 0.5 && (all - turned.abs()) / 2.0 < 0.5
}

/// `a` `op` `b`, each filled by its own rule, as one part that fills the same by either. The points and every sweep the library may run are
/// charged, and each sweep is held to what is charged for it.
pub(super) fn combined(budget: &mut Budget, a: &ClipPart, b: &ClipPart, op: BoolOp) -> Result<RPart, ClipError> {
    let points = path_points(&a.path).saturating_add(path_points(&b.path));
    let sweep = points.saturating_mul(SWEEP_A_POINT).saturating_add(SWEEP_FLOOR).min(MAX_SWEEP_WORK / SWEEPS_A_COMBINATION);
    let allowed = sweep.saturating_mul(SWEEPS_A_COMBINATION);
    if !budget.work(points.saturating_add(allowed)) {
        return Err(ClipError::TooBig);
    }
    crate::work::sweeps_allowed(allowed);
    let limits = Limits::default().with_sweep_work(sweep).with_crossings(sweep / WORK_A_CROSSING);
    let rule = |part: &ClipPart| if part.even_odd { FillRule::EvenOdd } else { FillRule::NonZero };
    let (x, y) = (PathData::from_bezpath(&bez_of(&a.path)), PathData::from_bezpath(&bez_of(&b.path)));
    let made = with_limits(limits, || try_boolean(&x, rule(a), &y, rule(b), op, DEFAULT_PRECISION)).map_err(|e| match e {
        PathOpsError::TooComplex => ClipError::TooBig,
        _ => ClipError::Cannot,
    })?;
    let path = path_of_bez(&made.to_bezpath());
    if path_points(&path) > MAX_CLIP_POINTS {
        return Err(ClipError::TooBig);
    }
    Ok(RPart { part: ClipPart { path, even_odd: false }, rect: None })
}

/// The path as the library takes it. A figure that does not start with a move starts where it is first drawn to.
fn bez_of(path: &Path) -> BezPath {
    let at = |p: [f32; 2]| Point::new(f64::from(p[0]), f64::from(p[1]));
    let mut bez = BezPath::new();
    for seg in &path.segs {
        match *seg {
            Seg::Move(p) => bez.move_to(at(p)),
            Seg::Line(p) | Seg::Cubic(p, ..) if bez.elements().is_empty() => bez.move_to(at(p)),
            Seg::Line(p) => bez.line_to(at(p)),
            Seg::Cubic(a, b, c) => bez.curve_to(at(a), at(b), at(c)),
            Seg::Close if bez.elements().is_empty() => {}
            Seg::Close => bez.close_path(),
        }
    }
    bez
}

fn path_of_bez(bez: &BezPath) -> Path {
    let to = |p: Point| [clamp(p.x), clamp(p.y)];
    let mut segs = Vec::with_capacity(bez.elements().len());
    let mut at = Point::ZERO;
    for element in bez.elements() {
        let (seg, end) = match *element {
            PathEl::MoveTo(p) => (Seg::Move(to(p)), p),
            PathEl::LineTo(p) => (Seg::Line(to(p)), p),
            PathEl::QuadTo(c, p) => {
                let cubic = QuadBez::new(at, c, p).raise();
                (Seg::Cubic(to(cubic.p1), to(cubic.p2), to(p)), p)
            }
            PathEl::CurveTo(a, b, p) => (Seg::Cubic(to(a), to(b), to(p)), p),
            PathEl::ClosePath => (Seg::Close, at),
        };
        segs.push(seg);
        at = end;
    }
    Path { segs }
}
