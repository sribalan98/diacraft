//! The geometry of the plain shapes: view boxes, `draw:points`, SVG path
//! data, the kinds of `draw:circle` and `draw:ellipse`, and `draw:regular-polygon`, as the rows of `Geometry` sections, each coordinate a share
//! of the frame with y flipped (a view-box point (*px*, *py*) of the box (*L*, *T*, *VW*, *VH*) is the share ((*px* - *L*) / *VW*,
//! 1 - (*py* - *T*) / *VH*)).
//!
//! **Bounded**: every command and every coordinate pair is charged to the page's budget ([`Budget`]) before it is
//! stored, and a single `draw:points` is held to [`crate::Limits::max_points`] pairs. Past either, `xml_too_complex`.
mod budget;
mod tokens;
mod view_box;

use std::f64::consts::PI;

use crate::error::OdgError;
use crate::read::values::units;
pub(crate) use budget::Budget;
pub(crate) use tokens::Tokens;
pub(crate) use view_box::ViewBox;

/// Why a view box is not one: `None` from [`view_box`] means the attribute is absent or unreadable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoxFault {
    /// A width or height of 0 (or less): a box that maps onto no frame.
    Empty,
}

/// The `C` and `D` of an elliptical arc row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ArcAxes {
    /// No turn: `C` the value 0 and `D` the formula `<k>*Width/Height`.
    Upright { k: f64 },
    /// Turned: `C` and `D` the formulas of `_ELLIPSE_THETA` and `_ELLIPSE_ECC` from the axis angle `c0` and ratio `d0` in the frame at
    /// the size it was read at.
    Turned { c0: f64, d0: f64 },
    /// A value of each: `C` 0 and `D` the ratio (a kind of `draw:ellipse` or `draw:circle` in a frame of no width or height).
    Values { d: f64 },
}

/// One row of a section, in shares of the frame. The variants are named after the model's row types.
#[expect(clippy::enum_variant_names, reason = "the variants are named after the model's row types")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Row {
    RelMoveTo(f64, f64),
    RelLineTo(f64, f64),
    /// End `X`, `Y`; first control `A`, `B`; second control `C`, `D`.
    RelCubBezTo {
        x: f64,
        y: f64,
        a: f64,
        b: f64,
        c: f64,
        d: f64,
    },
    /// End `X`, `Y`; control `A`, `B`.
    RelQuadBezTo {
        x: f64,
        y: f64,
        a: f64,
        b: f64,
    },
    /// End `X`, `Y`; the arc's middle point `A`, `B`; its axes.
    RelEllipticalArcTo {
        x: f64,
        y: f64,
        a: f64,
        b: f64,
        axes: ArcAxes,
    },
}

/// A section: its rows and whether it is open and so not filled (`NoFill` 1, R25 by ODF §20.118).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Section {
    pub rows: Vec<Row>,
    pub no_fill: bool,
}

/// Why path data could not be read: it breaks SVG's syntax.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Malformed;

/// A subpath being built, in view-box units.
struct Building {
    rows: Vec<Row>,
    start: (f64, f64),
    closed: bool,
}

/// The state of an SVG path being read, in view-box units and shares of the frame.
struct PathState<'a> {
    vb: &'a ViewBox,
    size: (f64, f64),
    out: Vec<Section>,
    sub: Option<Building>,
    pen: (f64, f64),
    /// The second control point of the last cubic, or the control of the last quadratic, for `S` and `T`.
    last_cubic: Option<(f64, f64)>,
    last_quad: Option<(f64, f64)>,
}

impl ArcAxes {
    /// The axes of the arc of a kind of `draw:ellipse` or `draw:circle` in a frame `w` by `h`, its curve in the box `square` of the
    /// frame in shares of it: `D`, the x axis over the y axis, is a formula of the frame, as the arc's points are shares of it, so that a
    /// resize keeps the arc the file gives. The factor of that formula is kept to six decimals: the quotient of the sides of frames in proportion
    /// differs in its last bits, and a save is to read back the formula it had. A frame of no width or height has no ratio: the value 1.
    pub(crate) fn of_kind(square: (f64, f64, f64, f64), w: f64, h: f64) -> ArcAxes {
        if w > 0.0 && h > 0.0 { ArcAxes::Upright { k: (square.2 / square.3 * 1e6).round().max(1.0) / 1e6 } } else { ArcAxes::Values { d: 1.0 } }
    }
}

/// `svg:viewBox`: four numbers separated by white space or commas. `Err(Empty)` for one of width or height 0 or less.
pub(crate) fn view_box(text: &str) -> Option<Result<ViewBox, BoxFault>> {
    let numbers: Vec<f64> =
        text.split(|c: char| c.is_ascii_whitespace() || c == ',').filter(|s| !s.is_empty()).map(units::number_any).collect::<Option<_>>()?;
    let [left, top, width, height] = numbers.as_slice() else { return None };
    if *width <= 0.0 || *height <= 0.0 {
        return Some(Err(BoxFault::Empty));
    }
    Some(Ok(ViewBox { left: *left, top: *top, width: *width, height: *height }))
}

/// The rectangle: one section of `RelMoveTo` (0, 0) and `RelLineTo` (1, 0), (1, 1), (0, 1), (0, 0).
pub(crate) fn rectangle() -> Vec<Section> {
    vec![Section {
        rows: vec![Row::RelMoveTo(0.0, 0.0), Row::RelLineTo(1.0, 0.0), Row::RelLineTo(1.0, 1.0), Row::RelLineTo(0.0, 1.0), Row::RelLineTo(0.0, 0.0)],
        no_fill: false,
    }]
}

/// `draw:points`: pairs `x,y` separated by white space. `None` when a pair cannot be read.
pub(crate) fn points(text: &str, max: usize, budget: &mut Budget) -> Result<Option<Vec<(f64, f64)>>, OdgError> {
    let mut out = Vec::new();
    for pair in text.split_ascii_whitespace() {
        if out.len() >= max {
            return Err(OdgError::TooComplex { what: "coordinate pairs in one draw:points", max: max as u64 });
        }
        budget.take(1)?;
        let Some((x, y)) = pair.split_once(',') else { return Ok(None) };
        let (Some(x), Some(y)) = (units::number_any(x), units::number_any(y)) else { return Ok(None) };
        out.push((x, y));
    }
    Ok(Some(out))
}

/// The section of a polyline (open, so `NoFill` 1) or polygon (closed by a `RelLineTo` to its first point) through `points`.
pub(crate) fn poly(points: &[(f64, f64)], vb: &ViewBox, closed: bool) -> Vec<Section> {
    let mut rows = Vec::with_capacity(points.len() + 1);
    for (i, (x, y)) in points.iter().enumerate() {
        let (sx, sy) = vb.share(*x, *y);
        rows.push(if i == 0 { Row::RelMoveTo(sx, sy) } else { Row::RelLineTo(sx, sy) });
    }
    if closed && let Some((x, y)) = points.first() {
        let (sx, sy) = vb.share(*x, *y);
        rows.push(Row::RelLineTo(sx, sy));
    }
    if rows.is_empty() {
        return Vec::new();
    }
    vec![Section { rows, no_fill: !closed }]
}

/// SVG path data (`svg:d`) as sections, one per subpath: `M` and `m` start a section; `L`, `H`, `V` give `RelLineTo`; `C` and `S`
/// `RelCubBezTo` (`S` reflecting the previous control point); `Q` and `T` `RelQuadBezTo`; `Z` closes back to the subpath's start, with no
/// row when the pen is there already; `A` gives `RelEllipticalArcTo` pieces. A subpath not closed by `Z` is open and so not filled.
/// `Err(Malformed)` for data that breaks the syntax; a budget passed is the read's error.
pub(crate) fn path(text: &str, vb: &ViewBox, size: (f64, f64), budget: &mut Budget) -> Result<Result<Vec<Section>, Malformed>, OdgError> {
    let mut t = Tokens::new(text);
    let mut state = PathState { vb, size, out: Vec::new(), sub: None, pen: (0.0, 0.0), last_cubic: None, last_quad: None };
    let mut command: Option<u8> = None;
    loop {
        if t.done() {
            break;
        }
        let c = match t.command() {
            Some(c) => c,
            None => match command {
                // A repeated command: after `M` the pairs are lines.
                Some(b'M') => b'L',
                Some(b'm') => b'l',
                Some(c) if !matches!(c, b'Z' | b'z') => c,
                _ => return Ok(Err(Malformed)),
            },
        };
        budget.take(1)?;
        command = Some(c);
        let relative = c.is_ascii_lowercase();
        let other = c.to_ascii_uppercase();
        let res = match other {
            b'M' => move_to(&mut t, &mut state, relative),
            b'Z' => close(&mut state),
            b'L' | b'H' | b'V' => line_to(&mut t, &mut state, other, relative),
            b'C' | b'S' | b'Q' | b'T' => curves(&mut t, &mut state, other, relative),
            b'A' => arc(&mut t, &mut state, relative),
            _ => Err(Malformed),
        };
        // More numbers after a command repeat it; numbers after `Z`, which takes none, are refused on the next pass, as no command repeats
        // after it.
        if res.is_err() {
            return Ok(Err(Malformed));
        }
    }
    finish(state.sub, &mut state.out);
    Ok(Ok(state.out))
}

/// Finishes the subpath being built: a subpath of more than its move is a section, open and so not filled unless it was closed.
fn finish(sub: Option<Building>, out: &mut Vec<Section>) {
    if let Some(b) = sub
        && b.rows.len() > 1
    {
        out.push(Section { rows: b.rows, no_fill: !b.closed });
    }
}

/// A point relative to the pen, when the command is lowercase.
fn rel(p: (f64, f64), pen: (f64, f64), relative: bool) -> (f64, f64) {
    if relative { (p.0 + pen.0, p.1 + pen.1) } else { p }
}

/// The next pair of numbers.
fn pair(t: &mut Tokens<'_>) -> Result<(f64, f64), Malformed> {
    Ok((t.number()?, t.number()?))
}

/// The subpath being built, started at the pen when there is none.
fn ensure_sub<'a>(state: &'a mut PathState<'_>) -> &'a mut Building {
    let vb = state.vb;
    let pen = state.pen;
    state.sub.get_or_insert_with(|| {
        let s = vb.share(pen.0, pen.1);
        Building { rows: vec![Row::RelMoveTo(s.0, s.1)], start: pen, closed: false }
    })
}

/// `M` and `m`: a new subpath at the point.
fn move_to(t: &mut Tokens<'_>, state: &mut PathState<'_>, relative: bool) -> Result<(), Malformed> {
    let p = rel(pair(t)?, state.pen, relative);
    finish(state.sub.take(), &mut state.out);
    let s = state.vb.share(p.0, p.1);
    state.sub = Some(Building { rows: vec![Row::RelMoveTo(s.0, s.1)], start: p, closed: false });
    state.pen = p;
    state.last_cubic = None;
    state.last_quad = None;
    Ok(())
}

/// `Z`: closes the subpath back to its start.
fn close(state: &mut PathState<'_>) -> Result<(), Malformed> {
    if let Some(b) = state.sub.as_mut() {
        if state.pen != b.start {
            let s = state.vb.share(b.start.0, b.start.1);
            b.rows.push(Row::RelLineTo(s.0, s.1));
        }
        b.closed = true;
        state.pen = b.start;
        let start = b.start;
        finish(state.sub.take(), &mut state.out);
        // A command after `Z` that is not a move starts a new subpath at the same point (SVG's rule).
        let s = state.vb.share(start.0, start.1);
        state.sub = Some(Building { rows: vec![Row::RelMoveTo(s.0, s.1)], start, closed: false });
    }
    state.last_cubic = None;
    state.last_quad = None;
    Ok(())
}

/// `L`, `H` and `V`: a line to the point.
fn line_to(t: &mut Tokens<'_>, state: &mut PathState<'_>, other: u8, relative: bool) -> Result<(), Malformed> {
    ensure_sub(state);
    let p = match other {
        b'L' => rel(pair(t)?, state.pen, relative),
        b'H' => {
            let x = t.number()?;
            (if relative { x + state.pen.0 } else { x }, state.pen.1)
        }
        _ => {
            let y = t.number()?;
            (state.pen.0, if relative { y + state.pen.1 } else { y })
        }
    };
    let s = state.vb.share(p.0, p.1);
    ensure_sub(state).rows.push(Row::RelLineTo(s.0, s.1));
    state.pen = p;
    state.last_cubic = None;
    state.last_quad = None;
    Ok(())
}

/// `C`, `S`, `Q` and `T`: a cubic or quadratic curve to the point.
fn curves(t: &mut Tokens<'_>, state: &mut PathState<'_>, other: u8, relative: bool) -> Result<(), Malformed> {
    ensure_sub(state);
    match other {
        b'C' | b'S' => {
            let c1 = if other == b'C' {
                rel(pair(t)?, state.pen, relative)
            } else {
                state.last_cubic.map_or(state.pen, |(x, y)| (2.0 * state.pen.0 - x, 2.0 * state.pen.1 - y))
            };
            let c2 = rel(pair(t)?, state.pen, relative);
            let p = rel(pair(t)?, state.pen, relative);
            let (s1, s2, s) = (state.vb.share(c1.0, c1.1), state.vb.share(c2.0, c2.1), state.vb.share(p.0, p.1));
            ensure_sub(state).rows.push(Row::RelCubBezTo { x: s.0, y: s.1, a: s1.0, b: s1.1, c: s2.0, d: s2.1 });
            state.pen = p;
            state.last_cubic = Some(c2);
            state.last_quad = None;
        }
        _ => {
            let q = if other == b'Q' {
                rel(pair(t)?, state.pen, relative)
            } else {
                state.last_quad.map_or(state.pen, |(x, y)| (2.0 * state.pen.0 - x, 2.0 * state.pen.1 - y))
            };
            let p = rel(pair(t)?, state.pen, relative);
            let (sq, s) = (state.vb.share(q.0, q.1), state.vb.share(p.0, p.1));
            ensure_sub(state).rows.push(Row::RelQuadBezTo { x: s.0, y: s.1, a: sq.0, b: sq.1 });
            state.pen = p;
            state.last_quad = Some(q);
            state.last_cubic = None;
        }
    }
    Ok(())
}

/// `A`: an elliptical arc to the point.
fn arc(t: &mut Tokens<'_>, state: &mut PathState<'_>, relative: bool) -> Result<(), Malformed> {
    ensure_sub(state);
    let (rx, ry) = (t.number()?, t.number()?);
    let phi = t.number()?;
    let (large, sweep) = (t.flag()?, t.flag()?);
    let p = rel(pair(t)?, state.pen, relative);
    let pen = state.pen;
    let vb = state.vb;
    let size = state.size;
    arc_rows(&mut ensure_sub(state).rows, pen, (rx, ry, phi), (large, sweep), p, vb, size);
    state.pen = p;
    state.last_cubic = None;
    state.last_quad = None;
    Ok(())
}

/// The rows of an SVG arc from `from` to `to`: the arc as SVG's implementation notes define it (centre, radii scaled up when too
/// small, F.6.5 and F.6.6), cut into pieces of at most 180 degrees, each one `RelEllipticalArcTo` with its end and its middle point (half
/// the piece's sweep of the ellipse's parameter). A radius of 0, or two equal ends, is a line or nothing, as SVG says.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the sweep is normalized to at most one turn, so pieces is 1 or 2 and i is at most it"
)]
fn arc_rows(rows: &mut Vec<Row>, from: (f64, f64), radii: (f64, f64, f64), flags: (bool, bool), to: (f64, f64), vb: &ViewBox, size: (f64, f64)) {
    let (mut rx, mut ry, phi_deg) = (radii.0.abs(), radii.1.abs(), radii.2);
    if from == to {
        return;
    }
    if rx == 0.0 || ry == 0.0 {
        let s = vb.share(to.0, to.1);
        rows.push(Row::RelLineTo(s.0, s.1));
        return;
    }
    let phi = phi_deg.to_radians();
    let (sin_phi, cos_phi) = phi.sin_cos();
    let (dx, dy) = ((from.0 - to.0) / 2.0, (from.1 - to.1) / 2.0);
    let (x1p, y1p) = (cos_phi * dx + sin_phi * dy, -sin_phi * dx + cos_phi * dy);
    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }
    let num = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p;
    let den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    let mut coef = if den == 0.0 { 0.0 } else { (num / den).max(0.0).sqrt() };
    if flags.0 == flags.1 {
        coef = -coef;
    }
    let (cxp, cyp) = (coef * rx * y1p / ry, -coef * ry * x1p / rx);
    let (cx, cy) = (cos_phi * cxp - sin_phi * cyp + (from.0 + to.0) / 2.0, sin_phi * cxp + cos_phi * cyp + (from.1 + to.1) / 2.0);
    let angle = |ux: f64, uy: f64, vx: f64, vy: f64| {
        let a = (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
        if a.is_finite() { a } else { 0.0 }
    };
    let theta1 = angle(1.0, 0.0, (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut sweep = angle((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry);
    if !flags.1 && sweep > 0.0 {
        sweep -= 2.0 * PI;
    } else if flags.1 && sweep < 0.0 {
        sweep += 2.0 * PI;
    }
    let point = |t: f64| {
        let (st, ct) = t.sin_cos();
        let (ex, ey) = (rx * ct, ry * st);
        (cos_phi * ex - sin_phi * ey + cx, sin_phi * ex + cos_phi * ey + cy)
    };
    let axes = if phi_deg.rem_euclid(360.0) == 0.0 {
        ArcAxes::Upright { k: (rx * vb.height) / (ry * vb.width) }
    } else {
        let (c0, d0) = frame_axes(rx, ry, phi, vb, size);
        ArcAxes::Turned { c0, d0 }
    };
    let pieces = ((sweep.abs() / PI) - 1e-9).ceil().max(1.0) as usize;
    let step = sweep / pieces as f64;
    for i in 0..pieces {
        let (t0, t1) = (theta1 + step * i as f64, theta1 + step * (i + 1) as f64);
        let end = if i + 1 == pieces { to } else { point(t1) };
        let mid = point((t0 + t1) / 2.0);
        let (se, sm) = (vb.share(end.0, end.1), vb.share(mid.0, mid.1));
        rows.push(Row::RelEllipticalArcTo { x: se.0, y: se.1, a: sm.0, b: sm.1, axes });
    }
}

/// The axis angle and ratio, in the frame at its size (inches, y up), of a view-box ellipse of half-axes `rx`, `ry` turned `phi`: the
/// image of the ellipse under the view box's map, whose axes are the singular vectors of that map's linear part (the `c0`, `d0`).
fn frame_axes(rx: f64, ry: f64, phi: f64, vb: &ViewBox, size: (f64, f64)) -> (f64, f64) {
    let (sx, sy) = (size.0 / vb.width, -size.1 / vb.height);
    let (s, c) = phi.sin_cos();
    // M = diag(sx, sy) * R(phi) * diag(rx, ry).
    let (a, b, cc, d) = (sx * c * rx, -sx * s * ry, sy * s * rx, sy * c * ry);
    let (e, f, g, h) = ((a + d) / 2.0, (a - d) / 2.0, (cc + b) / 2.0, (cc - b) / 2.0);
    let (q, r) = (e.hypot(h), f.hypot(g));
    let (major, minor) = (q + r, (q - r).abs());
    let beta = (g.atan2(f) + h.atan2(e)) / 2.0;
    let ratio = if minor > 0.0 { major / minor } else { 1.0 };
    (if beta.is_finite() { beta } else { 0.0 }, if ratio.is_finite() { ratio } else { 1.0 })
}

/// A point of a circle of the kinds: the angle `t` degrees, from the right-middle, counterclockwise as seen, as a share of the box
/// `(x0, y0, w, h)` given in shares of the frame.
fn kind_point(t: f64, square: (f64, f64, f64, f64)) -> (f64, f64) {
    let (x0, y0, w, h) = square;
    let (s, c) = t.to_radians().sin_cos();
    (x0 + w * (0.5 + 0.5 * c), y0 + h * (0.5 + 0.5 * s))
}

/// The kinds of `draw:ellipse` and `draw:circle` other than `full`: `section` a slice from the centre, `cut` a
/// segment closed by its chord, `arc` the open arc (`NoFill` 1). `square` is the box of the curve in shares of the frame (the whole frame for
/// an ellipse, the circle's centred square for a circle), and `axes` what the arc's `C` and `D` say. The arc runs from `start` to `end`
/// degrees counterclockwise; equal angles are no slice, and `None` says the shape is read as a full one.
pub(crate) fn kind(kind: &str, start: f64, end: f64, square: (f64, f64, f64, f64), axes: ArcAxes) -> Option<Vec<Section>> {
    let mut sweep = (end - start).rem_euclid(360.0);
    if sweep == 0.0 {
        return None;
    }
    if !sweep.is_finite() {
        sweep = 360.0;
    }
    let from = kind_point(start, square);
    let to = kind_point(start + sweep, square);
    let mid = kind_point(start + sweep / 2.0, square);
    let arc = Row::RelEllipticalArcTo { x: to.0, y: to.1, a: mid.0, b: mid.1, axes };
    let centre = (square.0 + square.2 / 2.0, square.1 + square.3 / 2.0);
    let section = match kind {
        "section" => Section {
            rows: vec![Row::RelMoveTo(centre.0, centre.1), Row::RelLineTo(from.0, from.1), arc, Row::RelLineTo(centre.0, centre.1)],
            no_fill: false,
        },
        "cut" => Section { rows: vec![Row::RelMoveTo(from.0, from.1), arc, Row::RelLineTo(from.0, from.1)], no_fill: false },
        "arc" => Section { rows: vec![Row::RelMoveTo(from.0, from.1), arc], no_fill: true },
        _ => return None,
    };
    Some(vec![section])
}

/// `draw:regular-polygon`: `corners` points evenly spaced on a circle, or with `concave` twice as many alternating with a circle of
/// `1 - sharpness` the radius, the first at the top (of the inner circle for an even concave one), counterclockwise as seen, the box of the
/// points scaled to the frame, as one closed section.
pub(crate) fn regular_polygon(corners: u32, concave: bool, sharpness: f64) -> Option<Vec<Section>> {
    if corners < 3 {
        return None;
    }
    let count = if concave { corners.checked_mul(2)? } else { corners };
    let inner = (1.0 - sharpness).clamp(0.0, 1.0);
    let first_inner = concave && corners.is_multiple_of(2);
    let mut points = Vec::with_capacity(count as usize);
    for k in 0..count {
        let angle = PI / 2.0 + 2.0 * PI * f64::from(k) / f64::from(count);
        let on_inner = concave && ((k % 2 == 0) == first_inner);
        let r = if on_inner { inner } else { 1.0 };
        points.push((r * angle.cos(), r * angle.sin()));
    }
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for (x, y) in &points {
        x0 = x0.min(*x);
        x1 = x1.max(*x);
        y0 = y0.min(*y);
        y1 = y1.max(*y);
    }
    let (w, h) = (x1 - x0, y1 - y0);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let share = |(x, y): (f64, f64)| ((x - x0) / w, (y - y0) / h);
    let mut rows: Vec<Row> = Vec::with_capacity(points.len() + 1);
    for (i, p) in points.iter().enumerate() {
        let (sx, sy) = share(*p);
        rows.push(if i == 0 { Row::RelMoveTo(sx, sy) } else { Row::RelLineTo(sx, sy) });
    }
    let (sx, sy) = share(*points.first()?);
    rows.push(Row::RelLineTo(sx, sy));
    Some(vec![Section { rows, no_fill: false }])
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/elements/geometry/tests.rs"]
mod tests;
