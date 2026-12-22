//! The outlines of the basic shapes and of path data, as kurbo paths in the user units of the element. Path data is read by `svgtypes`'
//! parser; arcs become curves here, with a tolerance in proportion to the size they will be drawn at and a count of segments that is
//! bounded whatever the radii say.

mod frame;
mod pen;
mod segments;

use diacraft_container::xml::El;
use kurbo::{BezPath, PathEl, Point, Rect, Shape as _, Vec2};
use svgtypes::{PathParser, PathSegment};

use super::error::ReadError;
use super::values::{Measure, length, numbers};
pub(super) use frame::Frame;
pub(super) use pen::Pen;
pub(super) use segments::Segments;

/// The control points' share of a quarter circle's radius.
const KAPPA: f64 = 0.552_284_749_830_793_4;

/// Where a path's data stands between commands.
#[derive(Default)]
struct State {
    pen: Point,
    start: Point,
    /// The second control point of the last cubic, for `S`.
    cubic: Option<Point>,
    /// The control point of the last quadratic, for `T`.
    quad: Option<Point>,
    /// The subpath was closed, so a command that draws begins a new one where it began.
    closed: bool,
}

/// A basic shape: its outline and, for a circle or an ellipse, its centre and radii.
pub(super) struct Outline {
    pub path: BezPath,
    pub ellipse: Option<(Point, f64, f64)>,
}

fn reflect(pen: Point, last: Option<Point>) -> Point {
    last.map_or(pen, |p| Point::new(2.0 * pen.x - p.x, 2.0 * pen.y - p.y))
}

/// Reads one command of path data into `pen`.
fn command(pen: &mut Pen<'_>, s: &mut State, segment: PathSegment, tolerance: f64) -> Result<(), ReadError> {
    let base = s.pen;
    let at = move |abs: bool, x: f64, y: f64| if abs { Point::new(x, y) } else { Point::new(base.x + x, base.y + y) };
    if s.closed && !matches!(segment, PathSegment::MoveTo { .. } | PathSegment::ClosePath { .. }) {
        pen.move_to(s.start)?;
        s.closed = false;
    }
    let (mut cubic, mut quad) = (None, None);
    match segment {
        PathSegment::MoveTo { abs, x, y } => {
            let p = at(abs, x, y);
            pen.move_to(p)?;
            (s.pen, s.start, s.closed) = (p, p, false);
        }
        PathSegment::LineTo { abs, x, y } => {
            let p = at(abs, x, y);
            pen.line_to(p)?;
            s.pen = p;
        }
        PathSegment::HorizontalLineTo { abs, x } => {
            let p = Point::new(if abs { x } else { base.x + x }, base.y);
            pen.line_to(p)?;
            s.pen = p;
        }
        PathSegment::VerticalLineTo { abs, y } => {
            let p = Point::new(base.x, if abs { y } else { base.y + y });
            pen.line_to(p)?;
            s.pen = p;
        }
        PathSegment::CurveTo { abs, x1, y1, x2, y2, x, y } => {
            let (a, b, p) = (at(abs, x1, y1), at(abs, x2, y2), at(abs, x, y));
            pen.curve_to(a, b, p)?;
            (s.pen, cubic) = (p, Some(b));
        }
        PathSegment::SmoothCurveTo { abs, x2, y2, x, y } => {
            let (a, b, p) = (reflect(base, s.cubic), at(abs, x2, y2), at(abs, x, y));
            pen.curve_to(a, b, p)?;
            (s.pen, cubic) = (p, Some(b));
        }
        PathSegment::Quadratic { abs, x1, y1, x, y } => {
            let (a, p) = (at(abs, x1, y1), at(abs, x, y));
            pen.quad_to(a, p)?;
            (s.pen, quad) = (p, Some(a));
        }
        PathSegment::SmoothQuadratic { abs, x, y } => {
            let (a, p) = (reflect(base, s.quad), at(abs, x, y));
            pen.quad_to(a, p)?;
            (s.pen, quad) = (p, Some(a));
        }
        PathSegment::EllipticalArc { abs, rx, ry, x_axis_rotation, large_arc, sweep, x, y } => {
            let p = at(abs, x, y);
            pen.arc(base, p, Vec2::new(rx, ry), x_axis_rotation, (large_arc, sweep), tolerance)?;
            s.pen = p;
        }
        PathSegment::ClosePath { .. } => {
            if !s.closed {
                pen.close()?;
                (s.pen, s.closed) = (s.start, true);
            }
        }
    }
    (s.cubic, s.quad) = (cubic, quad);
    Ok(())
}

/// The path that path data `d` describes, in user units, arcs within `tolerance`. The whole data must be well formed: a path that
/// breaks off in the middle is refused and not drawn up to there.
pub(super) fn path_data(d: &str, tolerance: f64, segments: &mut Segments) -> Result<BezPath, ReadError> {
    let mut pen = Pen::new(segments, "path");
    let mut state = State::default();
    for segment in PathParser::from(d) {
        let segment = segment.map_err(|_| ReadError::Malformed { element: "path", what: "path data that cannot be read" })?;
        command(&mut pen, &mut state, segment, tolerance)?;
    }
    Ok(pen.path)
}

/// A length attribute of `el`, `absent` when it has none.
fn attr(el: &El, element: &'static str, name: &str, m: Measure, absent: f64) -> Result<f64, ReadError> {
    match el.attr(name) {
        None => Ok(absent),
        Some(v) => length(v, m).ok_or(ReadError::Malformed { element, what: "an unreadable length" }),
    }
}

/// A radius attribute: `None` when absent or `auto`; a negative one is refused.
fn radius(el: &El, element: &'static str, name: &str, m: Measure) -> Result<Option<f64>, ReadError> {
    match el.attr(name).map(str::trim) {
        None | Some("auto") => Ok(None),
        Some(v) => length(v, m).filter(|n| *n >= 0.0).map(Some).ok_or(ReadError::Malformed { element, what: "an unreadable or negative radius" }),
    }
}

fn negative(element: &'static str) -> ReadError {
    ReadError::Malformed { element, what: "a negative size" }
}

/// A rectangle, with its corners rounded by `rx` and `ry` as the SVG language has them. `None` when it draws nothing.
fn rect(el: &El, f: Frame, segments: &mut Segments) -> Result<Option<Outline>, ReadError> {
    let x = attr(el, "rect", "x", f.x(), 0.0)?;
    let y = attr(el, "rect", "y", f.y(), 0.0)?;
    // SVG 2: a rect's width or height of `auto` computes to zero, and a zero side draws nothing.
    let side = |name: &str, m| match el.attr(name).map(str::trim) {
        None | Some("auto") => Ok(0.0),
        Some(v) => length(v, m).ok_or(ReadError::Malformed { element: "rect", what: "an unreadable length" }),
    };
    let w = side("width", f.x())?;
    let h = side("height", f.y())?;
    if w < 0.0 || h < 0.0 {
        return Err(negative("rect"));
    }
    let (rx, ry) = (radius(el, "rect", "rx", f.x())?, radius(el, "rect", "ry", f.y())?);
    if w == 0.0 || h == 0.0 {
        return Ok(None);
    }
    // A radius left out takes the other one's.
    let (rx, ry) = (rx.or(ry).unwrap_or(0.0).min(w / 2.0), ry.or(rx).unwrap_or(0.0).min(h / 2.0));
    let mut pen = Pen::new(segments, "rect");
    if rx > 0.0 && ry > 0.0 {
        rounded(&mut pen, Rect::new(x, y, x + w, y + h), rx, ry)?;
    } else {
        pen.move_to(Point::new(x, y))?;
        pen.line_to(Point::new(x + w, y))?;
        pen.line_to(Point::new(x + w, y + h))?;
        pen.line_to(Point::new(x, y + h))?;
        pen.close()?;
    }
    Ok(Some(Outline { path: pen.path, ellipse: None }))
}

/// A rectangle with rounded corners, clockwise on the screen from the top left.
fn rounded(pen: &mut Pen<'_>, r: Rect, rx: f64, ry: f64) -> Result<(), ReadError> {
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let p = Point::new;
    pen.move_to(p(r.x0 + rx, r.y0))?;
    pen.line_to(p(r.x1 - rx, r.y0))?;
    pen.curve_to(p(r.x1 - rx + kx, r.y0), p(r.x1, r.y0 + ry - ky), p(r.x1, r.y0 + ry))?;
    pen.line_to(p(r.x1, r.y1 - ry))?;
    pen.curve_to(p(r.x1, r.y1 - ry + ky), p(r.x1 - rx + kx, r.y1), p(r.x1 - rx, r.y1))?;
    pen.line_to(p(r.x0 + rx, r.y1))?;
    pen.curve_to(p(r.x0 + rx - kx, r.y1), p(r.x0, r.y1 - ry + ky), p(r.x0, r.y1 - ry))?;
    pen.line_to(p(r.x0, r.y0 + ry))?;
    pen.curve_to(p(r.x0, r.y0 + ry - ky), p(r.x0 + rx - kx, r.y0), p(r.x0 + rx, r.y0))?;
    pen.close()
}

/// An ellipse or a circle as four curves, and its centre and radii. `None` when it draws nothing.
fn ellipse(centre: Point, rx: f64, ry: f64, element: &'static str, segments: &mut Segments) -> Result<Option<Outline>, ReadError> {
    if rx == 0.0 || ry == 0.0 {
        return Ok(None);
    }
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let p = |x: f64, y: f64| Point::new(centre.x + x, centre.y + y);
    let mut pen = Pen::new(segments, element);
    pen.move_to(p(rx, 0.0))?;
    pen.curve_to(p(rx, ky), p(kx, ry), p(0.0, ry))?;
    pen.curve_to(p(-kx, ry), p(-rx, ky), p(-rx, 0.0))?;
    pen.curve_to(p(-rx, -ky), p(-kx, -ry), p(0.0, -ry))?;
    pen.curve_to(p(kx, -ry), p(rx, -ky), p(rx, 0.0))?;
    pen.close()?;
    Ok(Some(Outline { path: pen.path, ellipse: Some((centre, rx, ry)) }))
}

fn circle(el: &El, f: Frame, segments: &mut Segments) -> Result<Option<Outline>, ReadError> {
    let c = Point::new(attr(el, "circle", "cx", f.x(), 0.0)?, attr(el, "circle", "cy", f.y(), 0.0)?);
    let r = radius(el, "circle", "r", f.diagonal())?.unwrap_or(0.0);
    ellipse(c, r, r, "circle", segments)
}

fn oval(el: &El, f: Frame, segments: &mut Segments) -> Result<Option<Outline>, ReadError> {
    let c = Point::new(attr(el, "ellipse", "cx", f.x(), 0.0)?, attr(el, "ellipse", "cy", f.y(), 0.0)?);
    let (rx, ry) = (radius(el, "ellipse", "rx", f.x())?, radius(el, "ellipse", "ry", f.y())?);
    ellipse(c, rx.or(ry).unwrap_or(0.0), ry.or(rx).unwrap_or(0.0), "ellipse", segments)
}

fn line(el: &El, f: Frame, segments: &mut Segments) -> Result<Option<Outline>, ReadError> {
    let from = Point::new(attr(el, "line", "x1", f.x(), 0.0)?, attr(el, "line", "y1", f.y(), 0.0)?);
    let to = Point::new(attr(el, "line", "x2", f.x(), 0.0)?, attr(el, "line", "y2", f.y(), 0.0)?);
    let mut pen = Pen::new(segments, "line");
    pen.move_to(from)?;
    pen.line_to(to)?;
    Ok(Some(Outline { path: pen.path, ellipse: None }))
}

/// A polyline or a polygon.
fn polygon(el: &El, element: &'static str, close: bool, segments: &mut Segments) -> Result<Option<Outline>, ReadError> {
    let Some(text) = el.attr("points") else { return Ok(None) };
    // Two numbers a point: a list that may not be made into one is refused whole.
    let list = numbers(text, segments_left(segments).saturating_mul(2).saturating_add(2))
        .ok_or(ReadError::Malformed { element, what: "an unreadable list of points" })?;
    let (pairs, odd) = list.as_chunks::<2>();
    if !odd.is_empty() {
        return Err(ReadError::Malformed { element, what: "an odd number of coordinates" });
    }
    let mut points = pairs.iter().map(|[x, y]| Point::new(*x, *y));
    let Some(first) = points.next() else { return Ok(None) };
    if pairs.len() < 2 {
        return Ok(None);
    }
    let mut pen = Pen::new(segments, element);
    pen.move_to(first)?;
    for p in points {
        pen.line_to(p)?;
    }
    if close {
        pen.close()?;
    }
    Ok(Some(Outline { path: pen.path, ellipse: None }))
}

fn segments_left(segments: &Segments) -> usize {
    usize::try_from(segments.max.saturating_sub(segments.used)).unwrap_or(usize::MAX)
}

/// The outline of the shape element `name`: `None` when it draws nothing.
pub(super) fn outline(el: &El, name: &str, f: Frame, tolerance: f64, segments: &mut Segments) -> Result<Option<Outline>, ReadError> {
    match name {
        "rect" => rect(el, f, segments),
        "circle" => circle(el, f, segments),
        "ellipse" => oval(el, f, segments),
        "line" => line(el, f, segments),
        "polyline" => polygon(el, "polyline", false, segments),
        "polygon" => polygon(el, "polygon", true, segments),
        _ => {
            let Some(d) = el.attr("d") else { return Ok(None) };
            if d.trim().is_empty() || d.trim() == "none" {
                return Ok(None);
            }
            let path = path_data(d, tolerance, segments)?;
            Ok((path.elements().len() > 1).then_some(Outline { path, ellipse: None }))
        }
    }
}

/// Whether the nonzero rule and the even-odd rule fill `path` differently, found by looking at a grid of points inside its box. `None` when
/// looking would cost more than the path is worth.
pub fn rules_differ(path: &BezPath) -> Option<bool> {
    const GRID: u32 = 24;
    const MOST_LOOKS: u64 = 4_000_000;
    let segments = path.elements().len() as u64;
    if segments.saturating_mul(u64::from(GRID * GRID)) > MOST_LOOKS {
        return None;
    }
    // A subpath is filled as if closed.
    let mut closed = BezPath::new();
    let mut open = false;
    for el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) && open {
            closed.close_path();
        }
        open = !matches!(el, PathEl::ClosePath);
        closed.push(*el);
    }
    if open {
        closed.close_path();
    }
    let b = closed.bounding_box();
    let step = (b.width() / f64::from(GRID), b.height() / f64::from(GRID));
    for i in 0..GRID {
        for j in 0..GRID {
            let p = Point::new(b.x0 + (f64::from(i) + 0.4999) * step.0, b.y0 + (f64::from(j) + 0.5001) * step.1);
            let w = closed.winding(p);
            if (w != 0) != (w % 2 != 0) {
                return Some(true);
            }
        }
    }
    Some(false)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/geometry/tests.rs"]
mod tests;
