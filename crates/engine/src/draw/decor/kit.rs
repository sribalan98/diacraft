//! The short ways to say a piece of a design: boxes, paths and the pieces made of them. A place along a box is a share of it and a number of logical units ([`Co`]), and a box on the page is a
//! share of the page and a number of units ([`Len`]).

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use super::shape::{Co, Fill, Frame, Ink, Len, Line, Path, Piece, Seg, at, past};

/// Nothing.
pub(super) const ZERO: Len = Len::new(0.0, 0.0, 0.0);

/// A share of the page's width.
pub(super) const fn wide(share: f64) -> Len {
    Len::new(share, 0.0, 0.0)
}

/// A share of the page's height.
pub(super) const fn high(share: f64) -> Len {
    Len::new(0.0, share, 0.0)
}

/// A number of logical units.
pub(super) const fn units(n: f64) -> Len {
    Len::new(0.0, 0.0, n)
}

/// A box from its left and top edges (from the top left of the page) and its size.
pub(super) const fn boxed(left: Len, top: Len, width: Len, height: Len) -> Frame {
    Frame { left, top, width, height }
}

/// The whole page.
pub(super) const fn page() -> Frame {
    boxed(ZERO, ZERO, wide(1.0), high(1.0))
}

/// The share of a box given as a point.
pub(super) const fn p(x: f64, y: f64) -> (Co, Co) {
    (at(x), at(y))
}

/// A path through points, filled: it comes back to its first point.
pub(super) fn polygon(points: &[(Co, Co)]) -> Path {
    Path { segments: line_segments(points, true), filled: true, stroked: true }
}

/// A path through points that only strokes, left open.
pub(super) fn polyline(points: &[(Co, Co)]) -> Path {
    Path { segments: line_segments(points, false), filled: false, stroked: true }
}

/// A filled path through points that is not stroked.
pub(super) fn area(points: &[(Co, Co)]) -> Path {
    Path { segments: line_segments(points, true), filled: true, stroked: false }
}

fn line_segments(points: &[(Co, Co)], closed: bool) -> Vec<Seg> {
    let mut segments: Vec<Seg> = points.iter().enumerate().map(|(n, (x, y))| if n == 0 { Seg::Move(*x, *y) } else { Seg::Line(*x, *y) }).collect();
    if closed && let Some((x, y)) = points.first() {
        segments.push(Seg::Line(*x, *y));
    }
    segments
}

/// A path of several open strokes: each is a list of points, in one `Geometry` section.
pub(super) fn strokes(lines: &[Vec<(Co, Co)>]) -> Path {
    Path { segments: lines.iter().flat_map(|line| line_segments(line, false)).collect(), filled: false, stroked: true }
}

/// The corners of a whole box.
pub(super) const fn corners() -> [(Co, Co); 4] {
    [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)]
}

/// The rectangle that fills a box.
pub(super) fn rectangle() -> Path {
    polygon(&corners())
}

/// The line across the middle of a box that is wider than it is high.
pub(super) fn across() -> Path {
    polyline(&[p(0.0, 0.5), p(1.0, 0.5)])
}

/// The line down the middle of a box that is higher than it is wide.
pub(super) fn down() -> Path {
    polyline(&[p(0.5, 0.0), p(0.5, 1.0)])
}

/// A piece filled in `ink`: its paths take the fill, and none is stroked.
pub(super) fn solid(frame: Frame, ink: Ink, mut path: Path) -> Piece {
    path.stroked = false;
    path.filled = true;
    Piece { frame, paths: vec![path], fill: Some(Fill::Solid(ink)), line: None }
}

/// A piece of strokes in `ink`, `width` units wide.
pub(super) fn stroke(frame: Frame, ink: Ink, width: f64, path: Path) -> Piece {
    Piece { frame, paths: vec![path], fill: None, line: Some(Line { ink, width, transparency: 0.0 }) }
}

/// A piece filled in `fill` and outlined in `line`, `width` units wide.
pub(super) fn outlined(frame: Frame, fill: Ink, line: Ink, width: f64, mut path: Path) -> Piece {
    path.filled = true;
    path.stroked = true;
    Piece { frame, paths: vec![path], fill: Some(Fill::Solid(fill)), line: Some(Line { ink: line, width, transparency: 0.0 }) }
}

/// A filled area with a separate stroke along part of it: two paths, one shape.
pub(super) fn edged(frame: Frame, fill: Ink, line: Ink, width: f64, mut filled: Path, mut edge: Path) -> Piece {
    filled.filled = true;
    filled.stroked = false;
    edge.filled = false;
    edge.stroked = true;
    Piece { frame, paths: vec![filled, edge], fill: Some(Fill::Solid(fill)), line: Some(Line { ink: line, width, transparency: 0.0 }) }
}

/// A circle that fills a square box of `2 r` by `2 r` units, its centre at the share (`x`, `y`) of the page and the units (`dx`, `dy`) past it, filled in `ink`.
pub(super) fn disc(centre: (Len, Len), r: f64, ink: Ink) -> Piece {
    let frame = boxed(centre.0.minus(units(r)), centre.1.minus(units(r)), units(2.0 * r), units(2.0 * r));
    let path = Path { segments: vec![Seg::Circle { x: at(0.5), y: at(0.5), radius: 0.5 }], filled: true, stroked: false };
    Piece { frame, paths: vec![path], fill: Some(Fill::Solid(ink)), line: None }
}

/// A rectangle of a box whose corners are rounded with a circle of `r` units, going clockwise from the end of the top left corner.
pub(super) fn rounded(r: f64) -> Vec<Seg> {
    // The middle of a quarter circle stands this far in from the corner's two sides.
    let inset = r * (1.0 - FRAC_1_SQRT_2);
    let (lo, hi) = (past(0.0, r), past(1.0, -r));
    let (lo_in, hi_in) = (past(0.0, inset), past(1.0, -inset));
    let (zero, one) = (at(0.0), at(1.0));
    vec![
        Seg::Move(lo, zero),
        Seg::Line(hi, zero),
        Seg::Arc { to: (one, lo), via: (hi_in, lo_in) },
        Seg::Line(one, hi),
        Seg::Arc { to: (hi, one), via: (hi_in, hi_in) },
        Seg::Line(lo, one),
        Seg::Arc { to: (zero, hi), via: (lo_in, hi_in) },
        Seg::Line(zero, lo),
        Seg::Arc { to: (lo, zero), via: (lo_in, lo_in) },
    ]
}

/// A capsule: a rectangle whose short ends are half circles of radius `r` units (half the box's height).
pub(super) fn capsule(r: f64) -> Path {
    let (zero, one, half) = (at(0.0), at(1.0), at(0.5));
    let segments = vec![
        Seg::Move(past(0.0, r), zero),
        Seg::Line(past(1.0, -r), zero),
        Seg::Arc { to: (past(1.0, -r), one), via: (one, half) },
        Seg::Line(past(0.0, r), one),
        Seg::Arc { to: (past(0.0, r), zero), via: (zero, half) },
    ];
    Path { segments, filled: true, stroked: true }
}

/// The cubic curves that follow a circle round the centre (`cx`, `cy`) with the radius (`rx`, `ry`) in shares of a box, from the angle `from` to the angle `to` (radians, clockwise on
/// the page, 0 to the right). One curve covers at most a quarter turn.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "steps is a whole count from 1 to 8")]
pub(super) fn arc_curves(centre: (f64, f64), radius: (f64, f64), from: f64, to: f64) -> Vec<Seg> {
    let sweep = to - from;
    let steps = (sweep.abs() / FRAC_PI_2).ceil().max(1.0);
    // A quarter turn is the most one curve holds, so a whole circle is four.
    let steps = if steps.is_finite() { steps.min(8.0) } else { 1.0 };
    let step = sweep / steps;
    // The length of a control arm: four thirds of the tangent of a quarter of the step.
    let arm = 4.0 / 3.0 * (step / 4.0).tan();
    let place = |x: f64, y: f64| (centre.0 + radius.0 * x, centre.1 + radius.1 * y);
    let mut out = Vec::new();
    for n in 0..steps as u32 {
        let (a, b) = (from + step * f64::from(n), from + step * f64::from(n + 1));
        let (sin_a, cos_a) = a.sin_cos();
        let (sin_b, cos_b) = b.sin_cos();
        let c1 = place(cos_a - arm * sin_a, sin_a + arm * cos_a);
        let c2 = place(cos_b + arm * sin_b, sin_b - arm * cos_b);
        out.push(Seg::Curve { c1, c2, to: place(cos_b, sin_b) });
    }
    out
}
