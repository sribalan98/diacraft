//! A path being built, with every segment counted and every coordinate held to what a drawing may.

use kurbo::{Arc, BezPath, PathEl, Point, SvgArc, Vec2};

use crate::read::error::ReadError;
use crate::read::geometry::Segments;
use crate::read::values::bounded;

/// A chord no longer than this is a point.
const MIN_CHORD: f64 = 1.0e-9;
/// A radius no longer than this makes an arc a line (the parser of arcs takes it so).
const MIN_RADIUS: f64 = 1.0e-4;
/// The largest radius an arc may be given, as a share of the tolerance it is flattened with: it holds an arc to about a hundred curves.
const MOST_RADII_PER_TOLERANCE: f64 = 1.0e12;

/// A path being built, with every segment counted and every coordinate held to what a drawing may.
pub(in crate::read) struct Pen<'s> {
    pub path: BezPath,
    segments: &'s mut Segments,
    element: &'static str,
}

impl<'s> Pen<'s> {
    pub(in crate::read) fn new(segments: &'s mut Segments, element: &'static str) -> Pen<'s> {
        Pen { path: BezPath::new(), segments, element }
    }

    fn check(&self, points: &[Point]) -> Result<(), ReadError> {
        if points.iter().all(|p| bounded(p.x).is_some() && bounded(p.y).is_some()) {
            Ok(())
        } else {
            Err(ReadError::Malformed { element: self.element, what: "a coordinate too large to draw" })
        }
    }

    fn push(&mut self, el: PathEl, points: &[Point]) -> Result<(), ReadError> {
        self.check(points)?;
        self.segments.take(1)?;
        self.path.push(el);
        Ok(())
    }

    pub(in crate::read) fn move_to(&mut self, p: Point) -> Result<(), ReadError> {
        self.push(PathEl::MoveTo(p), &[p])
    }

    pub(in crate::read) fn line_to(&mut self, p: Point) -> Result<(), ReadError> {
        self.push(PathEl::LineTo(p), &[p])
    }

    pub(in crate::read) fn quad_to(&mut self, a: Point, p: Point) -> Result<(), ReadError> {
        self.push(PathEl::QuadTo(a, p), &[a, p])
    }

    pub(in crate::read) fn curve_to(&mut self, a: Point, b: Point, p: Point) -> Result<(), ReadError> {
        self.push(PathEl::CurveTo(a, b, p), &[a, b, p])
    }

    pub(in crate::read) fn close(&mut self) -> Result<(), ReadError> {
        self.push(PathEl::ClosePath, &[])
    }

    /// An elliptical arc from `from` to `to` as curves, as the SVG implementation notes define it (the radii made larger when too small).
    pub(super) fn arc(&mut self, from: Point, to: Point, radii: Vec2, turn: f64, flags: (bool, bool), tolerance: f64) -> Result<(), ReadError> {
        if from == to {
            return Ok(());
        }
        let (rx, ry) = (radii.x.abs(), radii.y.abs());
        if (to - from).hypot() < MIN_CHORD || rx < MIN_RADIUS || ry < MIN_RADIUS {
            return self.line_to(to);
        }
        let svg = SvgArc { from, to, radii: Vec2::new(rx, ry), x_rotation: (turn % 360.0).to_radians(), large_arc: flags.0, sweep: flags.1 };
        let Some(arc) = Arc::from_svg_arc(&svg) else { return self.line_to(to) };
        let reach = arc.radii.x.max(arc.radii.y);
        if !(reach.is_finite() && reach <= MOST_RADII_PER_TOLERANCE) {
            return Err(ReadError::Malformed { element: self.element, what: "an arc too large to draw" });
        }
        let tolerance = tolerance.max(reach / MOST_RADII_PER_TOLERANCE).max(1.0e-9);
        let mut pieces = arc.append_iter(tolerance);
        // The curves end at the arc's own end, so the last is put on `to` exactly.
        let mut next = pieces.next();
        while let Some(PathEl::CurveTo(a, b, p)) = next {
            next = pieces.next();
            self.curve_to(a, b, if next.is_none() { to } else { p })?;
        }
        Ok(())
    }
}
