//! The segments of a shape's outline on the page: each drawn row of its `Geometry` as one line, arc or curve.
//!
//! An extension line runs out from a segment as the person sees it: a side of a polygon, a whole arc, a whole curve. The outline of `geometry.rs` is cut finer than that (an arc
//! is several cubics), so the rows are drawn one at a time here, under the same budget and with the same sections left out (`NoSnap`, too many rows). An arc keeps the ellipse it
//! is part of.

use diacraft_doc::ShapeRef;
use diacraft_geom::{DrawStep, GeomRow, RowDraw, build_row_draws, circular_arc, elliptical_arc};
use kurbo::{
    Affine, CubicBez, Line, ParamCurve, ParamCurveArclen, ParamCurveDeriv, ParamCurveNearest, PathSeg, Point, QuadBez, Shape as _, Size, Vec2,
};

use super::round::Round;
use crate::draw::Reader;
use crate::snap::geometry::{Budget, Purpose, Section, each_section};
use crate::snap::index::COORD_LIMIT;

/// A line shorter than this, in paper inches, has no direction.
const SHORTEST: f64 = 1.0e-9;

/// The most pieces of a curve whose lengths are worked out for its midpoint: a curve of more has none.
const MAX_MEASURED: usize = 1_024;

/// How close a nearest place is worked out, in paper inches.
const ACCURACY: f64 = 1.0e-9;

/// How close the length of a curve is worked out, as a share of its size. A share and not a length: the search for the middle narrows by it, and a length of a hair on a curve of a
/// million inches is less than two numbers next to each other are apart, at which the search would not end.
const SHARE: f64 = 1.0e-9;

/// A curve flatter than this (one over its radius in inches) goes on as a straight line.
const FLAT: f64 = 1.0e-4;

/// How a segment is bent.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bend {
    Straight,
    /// An arc, or a whole ellipse: the ellipse it is part of.
    Round(Round),
    /// A spline or a Bezier curve.
    Free,
}

/// One segment of an outline, in paper inches on the page.
#[derive(Clone, Debug)]
pub(super) struct Segment {
    pieces: Vec<PathSeg>,
    bend: Bend,
    /// A whole ellipse, which has no ends.
    whole: bool,
}

/// Where a segment comes nearest to a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Near {
    pub at: Point,
    pub distance: f64,
    /// The way the segment runs there, if it has one.
    pub along: Option<Vec2>,
}

/// An end of a segment, or its middle: where it is, and the way the segment leaves it (at an end, out of the segment).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub at: Point,
    pub out: Vec2,
}

/// How a curve goes on past an end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum GoesOn {
    /// Along this ellipse.
    Round(Round),
    /// Straight on.
    Straight,
}

impl Segment {
    pub fn is_straight(&self) -> bool {
        self.bend == Bend::Straight
    }

    /// The ellipse the segment is part of, if it is an arc or a whole ellipse.
    pub fn round(&self) -> Option<Round> {
        if let Bend::Round(round) = self.bend { Some(round) } else { None }
    }

    /// Where the segment comes nearest to `p`, if it comes nearer than `within`. `weighed` counts the pieces whose nearest place was worked out: a piece whose box lies farther
    /// than the nearest so far is passed over, and past `most` none is looked at.
    pub fn nearest(&self, p: Point, within: f64, weighed: &mut usize, most: usize) -> Option<Near> {
        let mut best: Option<(f64, &PathSeg, f64)> = None;
        for piece in &self.pieces {
            let limit = best.map_or(within, |(d, ..)| d);
            let b = control_box(piece);
            let off = Vec2::new((b.x0 - p.x).max(p.x - b.x1).max(0.0), (b.y0 - p.y).max(p.y - b.y1).max(0.0));
            if off.hypot() > limit || *weighed >= most {
                continue;
            }
            *weighed += 1;
            let near = piece.nearest(p, ACCURACY);
            let d = near.distance_sq.max(0.0).sqrt();
            if d <= limit && best.is_none_or(|(b, ..)| d < b) {
                best = Some((d, piece, near.t));
            }
        }
        best.map(|(distance, piece, t)| Near { at: piece.eval(t), distance, along: along(piece, t) })
    }

    /// The two ends, its start first; none for a whole ellipse.
    pub fn ends(&self) -> Option<[Spot; 2]> {
        let (first, last) = (self.pieces.first()?, self.pieces.last()?);
        if self.whole {
            return None;
        }
        Some([Spot { at: first.start(), out: -along(first, 0.0)? }, Spot { at: last.end(), out: along(last, 1.0)? }])
    }

    /// Halfway along the segment; none for a whole ellipse, and for a curve of more pieces than are measured.
    pub fn middle(&self) -> Option<Spot> {
        if self.whole || self.pieces.len() > MAX_MEASURED {
            return None;
        }
        let close = |piece: &PathSeg| ACCURACY.max(SHARE * size_of(piece));
        let lengths: Vec<f64> = self.pieces.iter().map(|piece| piece.arclen(close(piece))).collect();
        let mut left = lengths.iter().sum::<f64>() / 2.0;
        for (piece, length) in self.pieces.iter().zip(&lengths) {
            if left <= *length {
                let t = if let PathSeg::Line(_) = piece { left / length } else { piece.inv_arclen(left, close(piece)) };
                let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
                return Some(Spot { at: piece.eval(t), out: along(piece, t)? });
            }
            left -= length;
        }
        None
    }

    /// How a curve goes on past its end (its start when `last` is false): an arc along its ellipse, and any other curve along the circle that fits it there (the same direction
    /// and the same bend). `None` for a line.
    pub fn goes_on(&self, last: bool) -> Option<GoesOn> {
        match self.bend {
            Bend::Straight => None,
            Bend::Round(round) => Some(GoesOn::Round(round)),
            Bend::Free => {
                let (piece, t) = if last { (self.pieces.last()?, 1.0) } else { (self.pieces.first()?, 0.0) };
                // One over the radius, positive for a curve that turns left as it is drawn.
                let bend = match piece {
                    PathSeg::Line(_) => 0.0,
                    PathSeg::Quad(q) => bend_of(q.deriv().eval(t).to_vec2(), q.deriv().deriv().eval(t).to_vec2()),
                    PathSeg::Cubic(c) => bend_of(c.deriv().eval(t).to_vec2(), c.deriv().deriv().eval(t).to_vec2()),
                };
                if !bend.is_finite() || bend.abs() < FLAT {
                    return Some(GoesOn::Straight);
                }
                let drawn = along(piece, t)?;
                Some(GoesOn::Round(Round::circle(piece.eval(t) + drawn.turn_90() / bend, 1.0 / bend.abs())))
            }
        }
    }
}

/// The way a piece runs at `t`, as a unit vector: that of a place a little way along where the curve stands still at `t`.
fn along(piece: &PathSeg, t: f64) -> Option<Vec2> {
    let way = match piece {
        PathSeg::Line(l) => l.p1 - l.p0,
        PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
        PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
    };
    let unit = |w: Vec2| Some(w / w.hypot()).filter(|u| u.is_finite());
    if way.hypot() > SHORTEST {
        return unit(way);
    }
    let (a, b) = if t < 0.5 { (t, t + 0.01) } else { (t - 0.01, t) };
    unit(piece.eval(b) - piece.eval(a))
}

/// One over the radius of the circle that fits a curve whose first and second derivatives are `d` and `dd`.
fn bend_of(d: Vec2, dd: Vec2) -> f64 {
    d.cross(dd) / d.hypot().powi(3)
}

/// The box round the control points of a piece, which holds it.
pub(in crate::snap) fn control_box(piece: &PathSeg) -> kurbo::Rect {
    match piece {
        PathSeg::Line(l) => l.bounding_box(),
        PathSeg::Quad(q) => kurbo::Rect::from_points(q.p0, q.p1).union_pt(q.p2),
        PathSeg::Cubic(c) => kurbo::Rect::from_points(c.p0, c.p1).union(kurbo::Rect::from_points(c.p2, c.p3)),
    }
}

/// How long and how high the box round the control points of a piece is, together: its length is at most three times that.
fn size_of(piece: &PathSeg) -> f64 {
    let b = control_box(piece);
    b.width() + b.height()
}

/// Whether the control points of a piece are numbers within [`COORD_LIMIT`] inches: a piece that goes past them is no segment of an outline, and is not worked with.
fn is_sane(piece: &PathSeg) -> bool {
    let c = piece.to_cubic();
    // A number that is none is within nothing.
    [c.p0, c.p1, c.p2, c.p3].iter().all(|p| p.x.abs() <= COORD_LIMIT && p.y.abs() <= COORD_LIMIT)
}

/// The ellipse a row draws an arc of from `from` to `to`, by the arithmetic the renderer draws it with; `None` for a row that is no arc.
fn ellipse_of(row: &GeomRow, from: Option<Point>, to: Point, size: Size) -> Option<Round> {
    let elliptic = |mid: Point, angle: f64, ratio: f64| {
        let arc = elliptical_arc(from?, mid, to, angle, ratio).ok()?;
        let (sin, cos) = arc.rotation.sin_cos();
        Some(Round { centre: arc.center, u: Vec2::new(cos, sin) * arc.radii.x, v: Vec2::new(-sin, cos) * arc.radii.y })
    };
    match row {
        GeomRow::ArcTo { bow, .. } => circular_arc(from?, to, *bow, size).ok().map(|arc| Round::circle(arc.center, arc.radius)),
        GeomRow::EllipticalArcTo { mid_x, mid_y, angle, ratio, .. } => elliptic(Point::new(*mid_x, *mid_y), *angle, *ratio),
        GeomRow::RelEllipticalArcTo { mid_x, mid_y, angle, ratio, .. } => {
            elliptic(Point::new(*mid_x * size.width, *mid_y * size.height), *angle, *ratio)
        }
        GeomRow::Ellipse { x, y, first_x, first_y, second_x, second_y } => {
            let centre = Point::new(*x, *y);
            Some(Round { centre, u: Point::new(*first_x, *first_y) - centre, v: Point::new(*second_x, *second_y) - centre })
        }
        _ => None,
    }
}

/// Adds the segments the rows of one section drew, carried to the page by `map`.
fn add(rows: &[GeomRow], draws: &[RowDraw], size: Size, map: Affine, out: &mut Vec<Segment>) {
    let mut pen: Option<Point> = None;
    for draw in draws {
        let Some(row) = rows.get(draw.first) else { continue };
        let (from, mut curved) = (pen, Vec::new());
        for step in &draw.steps {
            let end = match (*step, pen) {
                (DrawStep::Line(p), Some(start)) => {
                    let line = map * Line::new(start, p);
                    if (line.p1 - line.p0).hypot() > SHORTEST && is_sane(&PathSeg::Line(line)) {
                        out.push(Segment { pieces: vec![PathSeg::Line(line)], bend: Bend::Straight, whole: false });
                    }
                    p
                }
                (DrawStep::Quad(c, p), Some(start)) => {
                    curved.push(PathSeg::Quad(map * QuadBez::new(start, c, p)));
                    p
                }
                (DrawStep::Cubic(a, b, p), Some(start)) => {
                    curved.push(PathSeg::Cubic(map * CubicBez::new(start, a, b, p)));
                    p
                }
                (DrawStep::Jump(p) | DrawStep::Line(p) | DrawStep::Quad(_, p) | DrawStep::Cubic(_, _, p), _) => p,
            };
            pen = Some(end);
        }
        let whole = matches!(row, GeomRow::Ellipse { .. });
        if let (false, true, Some(to)) = (curved.is_empty(), curved.iter().all(is_sane), pen) {
            let bend = ellipse_of(row, from, to, size).and_then(|round| round.carried(map)).map_or(Bend::Free, Bend::Round);
            out.push(Segment { pieces: curved, bend, whole });
        }
        if whole {
            // An ellipse leaves no pen.
            pen = None;
        }
    }
}

/// The segments of the shape `at`, `k` being the drawing units to a paper inch, under `budget`. → them, and whether a section was left out for what it costs.
pub(super) fn segments(reader: &Reader<'_>, at: &ShapeRef, k: f64, budget: &mut Budget) -> (Vec<Segment>, bool) {
    let mut out = Vec::new();
    let left_out = each_section(reader, at, k, budget, Purpose::Snap, &mut |rows, size, map, bound| {
        let Ok(drawn) = build_row_draws(rows, size, bound) else { return Section::LeftOut };
        add(rows, &drawn.rows, size, map, &mut out);
        Section::Built { curve_work: drawn.curve_work, elements: drawn.rows.iter().map(|r| r.steps.len()).sum() }
    });
    (out, left_out > 0)
}
