//! The outline of a shape as the points of a scene's lines: curves as straight pieces that stay near them, and a path of too many points with as few left out as it takes.

use diacraft_geom::is_closed;
use diacraft_geom::kurbo::{Affine, Arc, BezPath, PathEl, Point, SvgArc};

use crate::draw::diagram_copy::outline::Step;

/// How near its curve a path stays, px, where its points are not too many.
const NEAR: f64 = 0.25;
/// How near its arc the curve of an arc is, as a part of [`NEAR`].
const ARC_SHARE: f64 = 0.02;
/// How often the distance is doubled in search of one that gives few enough points, and then halved again towards the least.
const DOUBLINGS: u32 = 40;
const HALVINGS: u32 = 6;
/// How many times the points that are kept a path may be cut into first, and the fewest it may always be cut into.
const CUTS: usize = 4;
const FEW_CUTS: usize = 1_024;
/// How near its arc the curve of a large arc is, as a part of the arc's radius: nearer takes curves without number.
const ARC_PART: f64 = 1e-9;

/// A figure of an outline, in the shape's own frame.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Figure {
    path: BezPath,
    pub closed: bool,
}

/// The directions from a point that pass near enough to each point since.
struct Wedge {
    from: [f64; 2],
    /// The middle of the wedge when it was first narrower than all round, and how far it reaches to each side of it, radians.
    axis: Option<(f64, f64, f64)>,
    /// How far the farthest point is.
    reach: f64,
}

impl Wedge {
    fn from(from: [f64; 2]) -> Wedge {
        Wedge { from, axis: None, reach: 0.0 }
    }

    /// Whether the piece may end at `p`: then the wedge is narrowed by it.
    fn takes(&mut self, p: [f64; 2], near: f64) -> bool {
        let (dx, dy) = (p[0] - self.from[0], p[1] - self.from[1]);
        let away = dx.hypot(dy);
        if away <= near {
            // It is near the start, so near every piece from there; but the piece may not have gone out and come back.
            return self.reach <= near;
        }
        if away + near < self.reach {
            return false;
        }
        self.reach = self.reach.max(away);
        let direction = dy.atan2(dx);
        let half = (near / away).min(1.0).asin();
        let Some((axis, low, high)) = self.axis else {
            self.axis = Some((direction, -half, half));
            return true;
        };
        let turn = std::f64::consts::TAU;
        let off = (direction - axis + turn / 2.0).rem_euclid(turn) - turn / 2.0;
        if !(low..=high).contains(&off) {
            return false;
        }
        self.axis = Some((axis, low.max(off - half), high.min(off + half)));
        true
    }
}

/// The figures of a section: a run of steps that begins where the one before it ended goes on with it, as the fill takes the two for one, and a figure is closed when it ends where it began.
/// `scale` is how many px a unit of the frame is.
pub(super) fn figures(steps: &[Step], scale: f64) -> Vec<Figure> {
    let mut out: Vec<Figure> = Vec::new();
    let mut now = BezPath::new();
    let (mut start, mut pen) = (Point::ORIGIN, Point::ORIGIN);
    let tolerance = if scale > 0.0 { NEAR * ARC_SHARE / scale } else { NEAR };
    let end = |now: &mut BezPath, closed: bool, out: &mut Vec<Figure>| {
        let path = std::mem::take(now);
        if path.elements().len() > 1 {
            out.push(Figure { path, closed });
        }
    };
    for step in steps {
        if let Step::Move(p) = *step {
            let goes_on = !now.elements().is_empty() && is_closed(pen, p);
            if !goes_on {
                end(&mut now, is_closed(start, pen), &mut out);
                now.move_to(p);
                start = p;
            }
            pen = p;
            continue;
        }
        if now.elements().is_empty() {
            now.move_to(pen);
            start = pen;
        }
        match *step {
            Step::Line(p) => now.line_to(p),
            Step::Quad(c, p) => now.quad_to(c, p),
            Step::Cubic(a, b, p) => now.curve_to(a, b, p),
            Step::Arc { to, radii, rotation, sweep } => {
                let tolerance = tolerance.max(radii.x.abs().max(radii.y.abs()) * ARC_PART);
                let arc = SvgArc { from: pen, to, radii, x_rotation: rotation, large_arc: sweep.abs() > std::f64::consts::PI, sweep: sweep > 0.0 };
                // An arc so large that its numbers are past use is drawn straight, as one with no radius is.
                let usable =
                    |arc: &Arc| arc.center.is_finite() && arc.radii.is_finite() && arc.start_angle.is_finite() && arc.sweep_angle.is_finite();
                match Arc::from_svg_arc(&arc).filter(usable) {
                    Some(arc) if tolerance.is_finite() => now.extend(arc.append_iter(tolerance)),
                    _ => now.line_to(to),
                }
            }
            Step::Close => {
                end(&mut now, true, &mut out);
                pen = start;
                continue;
            }
            Step::Move(_) => {}
        }
        pen = end_of(step).unwrap_or(pen);
    }
    end(&mut now, is_closed(start, pen), &mut out);
    out
}

pub(in crate::draw::copy::diagram_copy) fn end_of(step: &Step) -> Option<Point> {
    match *step {
        Step::Move(p) | Step::Line(p) | Step::Quad(_, p) | Step::Cubic(_, _, p) | Step::Arc { to: p, .. } => Some(p),
        Step::Close => None,
    }
}

/// The points of `figure` through `to_px`, at most `most` of them, a closed one ending at its first; and how far, px, they may be from what is drawn. None of a figure whose numbers are past
/// use.
pub(super) fn points(figure: &Figure, to_px: Affine, most: usize) -> (Vec<[f64; 2]>, f64) {
    let path = to_px * &figure.path;
    let Some(nearest) = nearest(&path, most) else { return (Vec::new(), f64::INFINITY) };
    fewest(most, nearest, |near| {
        let mut points = flattened(&path, figure.closed, near);
        if near > NEAR {
            points = thinned(&points, near / 2.0);
        }
        points
    })
}

/// How near its curves a path can stay with no more cuts than a few times `most`: [`NEAR`], and further for one of curves so large that the cuts at that would not end. Worked out from the
/// control points, before any is cut: a curve is cut into at most `sqrt(m / near) + 1` pieces for the largest second difference `m` of its control points. `None` for numbers past use.
#[expect(clippy::cast_precision_loss, reason = "most is at most MOST_POINTS (20,000), exact in f64")]
fn nearest(path: &BezPath, most: usize) -> Option<f64> {
    let bend = |a: Point, b: Point, c: Point| (a.x - 2.0 * b.x + c.x).hypot(a.y - 2.0 * b.y + c.y);
    let (mut pen, mut roots) = (Point::ORIGIN, 0.0_f64);
    for el in path.elements() {
        let bent = match *el {
            PathEl::QuadTo(a, p) => bend(pen, a, p),
            PathEl::CurveTo(a, b, p) => bend(pen, a, b).max(bend(a, b, p)),
            _ => 0.0,
        };
        roots += bent.sqrt();
        pen = el.end_point().unwrap_or(pen);
        if !(pen.is_finite() && roots.is_finite()) {
            return None;
        }
    }
    let cuts = most.saturating_mul(CUTS).max(FEW_CUTS) as f64;
    Some(NEAR.max((roots / cuts).powi(2))).filter(|near| near.is_finite())
}

/// The points `make` gives at the smallest distance from `nearest` up at which they are at most `most`, and the distance.
fn fewest(most: usize, nearest: f64, make: impl Fn(f64) -> Vec<[f64; 2]>) -> (Vec<[f64; 2]>, f64) {
    let (mut near, mut points) = (nearest, make(nearest));
    let mut doublings = 0;
    while points.len() > most && doublings < DOUBLINGS {
        near *= 2.0;
        doublings += 1;
        points = make(near);
    }
    if doublings > 0 {
        let (mut low, mut high) = (near / 2.0, near);
        for _ in 0..HALVINGS {
            let middle = (low + high) / 2.0;
            let tried = make(middle);
            if tried.len() > most {
                low = middle;
            } else {
                (high, points) = (middle, tried);
            }
        }
        near = high;
    }
    points.truncate(most);
    (points, near)
}

/// Whether all of `points` lie on one line, within a thousandth of a pixel.
pub(super) fn is_flat(points: &[[f64; 2]]) -> bool {
    const NEARLY: f64 = 1e-3;
    let Some(&[x, y]) = points.first() else { return true };
    let off = |p: &[f64; 2]| (p[0] - x).hypot(p[1] - y);
    let Some(far) = points.iter().max_by(|a, b| off(a).total_cmp(&off(b))) else { return true };
    let (length, across, down) = (off(far), far[0] - x, far[1] - y);
    points.iter().all(|p| ((p[0] - x) * down - (p[1] - y) * across).abs() <= NEARLY * length)
}

/// A path as straight pieces no further than `near` from it. A thinning takes the other half of a distance greater than [`NEAR`].
fn flattened(path: &BezPath, closed: bool, near: f64) -> Vec<[f64; 2]> {
    let mut points: Vec<[f64; 2]> = Vec::new();
    kurbo::flatten(path.iter(), if near > NEAR { near / 2.0 } else { near }, |el| {
        if let PathEl::MoveTo(p) | PathEl::LineTo(p) = el {
            let p = [p.x, p.y];
            // A point drawn twice draws nothing.
            if points.last() != Some(&p) {
                points.push(p);
            }
        }
    });
    if closed && let Some(&first) = points.first() {
        // The last point is the first itself, not one a rounding away.
        let near_first = |p: &[f64; 2]| (p[0] - first[0]).hypot(p[1] - first[1]) <= 1e-6;
        while points.len() > 1 && points.last().is_some_and(near_first) {
            points.pop();
        }
        // A figure that is all at one place draws nothing.
        if points.len() > 1 {
            points.push(first);
        }
    }
    points
}

/// `points` without those that lie within `near` of the line that is drawn in their place. The first and the last stay.
///
/// From each point kept, the directions that pass within `near` of every point since are a wedge; the first point that is outside the wedge, or that turns back along it, ends the piece at
/// the point before. Each point is looked at once.
fn thinned(points: &[[f64; 2]], near: f64) -> Vec<[f64; 2]> {
    let Some((&first, rest)) = points.split_first() else { return Vec::new() };
    // A point may lie this far to the side of its piece, and this far past its end.
    let near = near / std::f64::consts::SQRT_2;
    let mut out = vec![first];
    let mut wedge = Wedge::from(first);
    let mut before = first;
    for &p in rest {
        if !wedge.takes(p, near) {
            out.push(before);
            wedge = Wedge::from(before);
            wedge.takes(p, near);
        }
        before = p;
    }
    if rest.is_empty() {
        return out;
    }
    out.push(before);
    out
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/scene/path/tests.rs"]
mod tests;
