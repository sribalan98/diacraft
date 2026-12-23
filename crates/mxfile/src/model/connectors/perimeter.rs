//! The perimeter of a shape: where the line from a shape's centre toward a point crosses its outline, and the frame a shape's own places are
//! carried to the page through.
//!
//! **The outline is the shape's own** (the table): a box for the box-shaped and the stand-ins, an ellipse for the ellipses (and a 6 px disc for a waypoint), and for the polygons
//! and the cylinders and the document the first path the outline module builds for it, its arcs flattened to sixteen steps each. It is measured in the shape's own box, in px from its
//! top-left corner with y down, as the outline is built, and carried to the page by [`Xf`]: mirrored within the box (a flip of the shape's own, the outline of a group being mirrored when it is
//! built) and then turned about the box's centre, as draw.io draws it (S-R20). A crossing is worked out in the box and carried out, so a turned or mirrored shape needs no special case.
//!
//! The nearest crossing on the ray wins. A deep notch can put the box centre outside the polygon. If the ray misses, use the nearest crossing behind the centre on the same line.

mod outline;
mod xf;
use crate::model::figures::outlines::{Ctx, Family, Seg, paths};
use crate::read::geom::Pt;
use crate::style::Style;
pub(in crate::model) use outline::Outline;
pub(in crate::model) use xf::Xf;

/// The steps an arc of an outline is flattened to.
const ARC_STEPS: u32 = 16;

/// The radius of a `waypoint`'s disc, in px.
const WAYPOINT_RADIUS: f64 = 3.0;

/// The outline of a shape of `family` with `style` in a box of `w` by `h` px; `flip` mirrors it (a group's outline is built mirrored, a shape's mirror is its cell's).
pub(in crate::model) fn outline(family: Family, style: &Style, w: f64, h: f64, flip: (bool, bool)) -> Outline {
    match family {
        Family::Box | Family::Image | Family::Stencil | Family::Stand | Family::Swimlane | Family::Process | Family::PartialRect | Family::Line => {
            Outline::Rect
        }
        Family::Ellipse | Family::DoubleEllipse => Outline::Ellipse { rx: w * 0.5, ry: h * 0.5 },
        Family::Waypoint => Outline::Ellipse { rx: WAYPOINT_RADIUS, ry: WAYPOINT_RADIUS },
        Family::Rhombus
        | Family::Triangle
        | Family::Hexagon
        | Family::Parallelogram
        | Family::Trapezoid
        | Family::Step
        | Family::Note
        | Family::Card
        | Family::Cylinder
        | Family::Document => {
            let ctx = Ctx { style, w, h, direction: style.direction(), body_filled: false };
            let first = paths(family, &ctx, flip).into_iter().next();
            first.map_or(Outline::Rect, |path| polygon(&path.segs, w, h))
        }
    }
}

/// The corners of a path of the outline module, in px: its lines as they are and each arc flattened to [`ARC_STEPS`] points of the half ellipse that joins its two ends through `via`.
fn polygon(segs: &[Seg], w: f64, h: f64) -> Outline {
    let mut points: Vec<Pt> = Vec::with_capacity(segs.len().saturating_add(2 * ARC_STEPS as usize));
    let mut pen = (0.0f64, 0.0f64);
    for seg in segs {
        match *seg {
            Seg::Move(x, y) | Seg::Line(x, y) => {
                points.push(Pt { x: x * w, y: y * h });
                pen = (x, y);
            }
            Seg::Arc { to, via, .. } => {
                // A half ellipse: its ends are opposite ends of one axis, and `via` is the end of the other half-axis.
                let c = ((pen.0 + to.0) * 0.5, (pen.1 + to.1) * 0.5);
                let a = (pen.0 - c.0, pen.1 - c.1);
                let b = (via.0 - c.0, via.1 - c.1);
                for i in 1..=ARC_STEPS {
                    let t = std::f64::consts::PI * f64::from(i) / f64::from(ARC_STEPS);
                    let (sin, cos) = t.sin_cos();
                    points.push(Pt { x: (c.0 + a.0 * cos + b.0 * sin) * w, y: (c.1 + a.1 * cos + b.1 * sin) * h });
                }
                pen = to;
            }
            Seg::Ellipse(_) => {}
        }
    }
    if points.len() < 3 { Outline::Rect } else { Outline::Poly(points) }
}

/// Where the level line `y = at` (or, not `level`, the upright line `x = at`) crosses `outline` in a box of `w` by `h` px: the coordinate along the line of the crossing
/// on the low side (left or top) when `low`, else on the high side. `None` when the line misses the outline.
pub(in crate::model) fn on_line(outline: &Outline, w: f64, h: f64, level: bool, at: f64, low: bool) -> Option<f64> {
    let (along, across) = if level { (w, h) } else { (h, w) };
    match outline {
        Outline::Rect => (0.0..=across).contains(&at).then_some(if low { 0.0 } else { along }),
        Outline::Ellipse { rx, ry } => {
            let (near, off) = if level { (*rx, *ry) } else { (*ry, *rx) };
            let share = (at - across * 0.5) / off;
            (share.abs() <= 1.0).then(|| {
                let reach = near * (1.0 - share * share).sqrt();
                if low { along * 0.5 - reach } else { along * 0.5 + reach }
            })
        }
        Outline::Poly(points) => {
            let turned = |p: Pt| if level { (p.x, p.y) } else { (p.y, p.x) };
            let mut best: Option<f64> = None;
            let mut keep = |v: f64| best = Some(best.map_or(v, |b| if low { b.min(v) } else { b.max(v) }));
            for (i, p) in points.iter().enumerate() {
                let Some(q) = points.get((i + 1) % points.len().max(1)) else { continue };
                let ((pa, pb), (qa, qb)) = (turned(*p), turned(*q));
                if (pb - at) * (qb - at) > 0.0 {
                    continue;
                }
                if (qb - pb).abs() < 1.0e-12 {
                    keep(pa);
                    keep(qa);
                } else {
                    keep(pa + (at - pb) * (qa - pa) / (qb - pb));
                }
            }
            best
        }
    }
}

/// Where the ray from the centre of a box of `w` by `h` px toward `toward` (a point of the box's own frame) leaves `outline`: the box's own frame again. The centre when the box has
/// no size or `toward` is the centre.
pub(in crate::model) fn crossing(outline: &Outline, w: f64, h: f64, toward: Pt) -> Pt {
    let c = Pt { x: w * 0.5, y: h * 0.5 };
    let (dx, dy) = (toward.x - c.x, toward.y - c.y);
    if !(dx.is_finite() && dy.is_finite()) || (dx.abs() < 1.0e-12 && dy.abs() < 1.0e-12) {
        return c;
    }
    let t = match outline {
        Outline::Rect => rect_t(w, h, dx, dy),
        Outline::Ellipse { rx, ry } => ellipse_t(*rx, *ry, dx, dy),
        Outline::Poly(_) if w == 0.0 || h == 0.0 => rect_t(w, h, dx, dy),
        Outline::Poly(points) => match poly_t(points, c, dx, dy) {
            Some(t) => Some(t),
            // No side crosses the line, even behind the centre. A vertex still belongs to the outline.
            None => return points.first().copied().unwrap_or(c),
        },
    };
    match t {
        Some(t) if t.is_finite() => Pt { x: c.x + dx * t, y: c.y + dy * t },
        _ => c,
    }
}

/// The share of `(dx, dy)` that reaches the sides of a box of `w` by `h` from its centre.
fn rect_t(w: f64, h: f64, dx: f64, dy: f64) -> Option<f64> {
    let tx = if dx == 0.0 { f64::INFINITY } else { (w * 0.5) / dx.abs() };
    let ty = if dy == 0.0 { f64::INFINITY } else { (h * 0.5) / dy.abs() };
    let t = tx.min(ty);
    t.is_finite().then_some(t)
}

/// The share of `(dx, dy)` that reaches an ellipse of half-axes `rx` and `ry` from its centre.
fn ellipse_t(rx: f64, ry: f64, dx: f64, dy: f64) -> Option<f64> {
    if rx <= 0.0 || ry <= 0.0 {
        return None;
    }
    let k = (dx / rx).powi(2) + (dy / ry).powi(2);
    (k > 0.0).then(|| 1.0 / k.sqrt())
}

/// The first crossing from the box centre along the ray. Keep the closest crossing behind it in the same walk in case the forward ray misses.
fn poly_t(points: &[Pt], c: Pt, dx: f64, dy: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    let mut behind: Option<f64> = None;
    for (i, p) in points.iter().enumerate() {
        let Some(q) = points.get((i + 1) % points.len().max(1)) else { continue };
        let (ex, ey) = (q.x - p.x, q.y - p.y);
        let det = dx * ey - dy * ex;
        if det.abs() < 1.0e-12 {
            continue;
        }
        let (px, py) = (p.x - c.x, p.y - c.y);
        let t = (px * ey - py * ex) / det;
        let s = (px * dy - py * dx) / det;
        if (-1.0e-9..=1.0 + 1.0e-9).contains(&s) {
            if t > 1.0e-12 {
                best = Some(best.map_or(t, |b| b.min(t)));
            } else {
                behind = Some(behind.map_or(t, |b| b.max(t)));
            }
        }
    }
    best.or(behind)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/perimeter/tests.rs"]
mod tests;
