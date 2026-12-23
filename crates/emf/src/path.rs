//! Paths as path brackets: each figure an `EMR_MOVETOEX` to its start, runs of `EMR_POLYLINETO` and `EMR_POLYBEZIERTO` (a quadratic raised to its cubic), cut at the points a record holds, and `EMR_CLOSEFIGURE` when it is closed.
//!
//! A path is read twice, once to plan it (its box, its points, whether every coordinate is in range) without allocating, and once to write it; both round the
//! same numbers the same way. A figure that is only a start point is left out.
//!
//! **Outlines** ([`outline`]): the area a line covers, flattened and rounded to whole twips, in fixed bytes (no repeated point and none on the line
//! through its neighbours, each figure from its point of least y then x, the largest clockwise, the figures in the order of their first points), so that the
//! bytes do not hang on the order a library gives. **EMF+ paths** ([`floats`]) are the same figures as `f32` points in an item's units,
//! from twips and not rounded, each point with its type and the last point of a closed figure flagged.

mod figure;
mod plan;
mod writer;

pub(crate) use figure::Figure;
pub(crate) use plan::Plan;

use diacraft_sort::SharedSort as _;
use kurbo::{Affine, BezPath, Cap, PathEl, Point};

use crate::limits::{MAX_LINE_POINTS, MAX_TWIPS};
use crate::num::round_within;
use crate::plus::{Floats, POINT_BEZIER, POINT_CLOSE, POINT_LINE, POINT_START, Unit};
use crate::records::{Out, ty};
use writer::Writer;

/// One step of a figure, in whole twips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Start([i32; 2]),
    Line([i32; 2]),
    Cubic([i32; 2], [i32; 2], [i32; 2]),
    Close,
}

/// One segment of a figure, in whole twips: a line or a cubic curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seg {
    Line([i32; 2]),
    Cubic([i32; 2], [i32; 2], [i32; 2]),
}

/// The figures of a line's outline (steps 4 and the fixed bytes), or why there are none.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outline {
    /// The figures, each at least 3 points in whole twips, as [`fixed`] leaves them. Empty when the outline covers nothing.
    Figures(Vec<Vec<[i32; 2]>>),
    /// A point lies past [`MAX_TWIPS`] or is not a number: the line is left out.
    OutOfRange,
    /// More points than `cap` came of flattening it: the picture is refused in the words of the points cap.
    TooMany,
}

/// The figures of `path` taken through `m` to twips and rounded, or `None` when a coordinate is left out.
pub(crate) fn figures(path: impl IntoIterator<Item = PathEl>, m: Affine) -> Option<Vec<Figure>> {
    let mut out: Vec<Figure> = Vec::new();
    let mut cur: Option<Figure> = None;
    let ok = walk(path, m, &mut |s| match s {
        Step::Start(p) => {
            out.extend(cur.take());
            cur = Some(Figure { start: p, segs: Vec::new(), closed: false });
        }
        Step::Line(p) => {
            if let Some(f) = cur.as_mut() {
                f.segs.push(Seg::Line(p));
            }
        }
        Step::Cubic(a, b, p) => {
            if let Some(f) = cur.as_mut() {
                f.segs.push(Seg::Cubic(a, b, p));
            }
        }
        Step::Close => {
            if let Some(f) = cur.as_mut() {
                f.closed = true;
            }
        }
    });
    out.extend(cur);
    ok.then_some(out)
}

fn rounded(p: Point) -> Option<[i32; 2]> {
    Some([round_within(p.x, MAX_TWIPS)?, round_within(p.y, MAX_TWIPS)?])
}

/// [`figures`] of `path` as a round pen's records draw it: each dot [`dots_seen`] `least` twips long.
pub(crate) fn pen_figures(path: &[PathEl], m: Affine, least: f64) -> Option<Vec<Figure>> {
    dots_seen(path, m, least).map_or_else(|| figures(path.iter().copied(), m), |seen| figures(seen, Affine::IDENTITY))
}

/// The line that is stroked into an outline: under round or square caps each dot of `twips` is `least` twips long, so that its
/// area is not lost in the rounding; under flat caps it is as it is.
pub(crate) fn capped_dots(twips: BezPath, cap: Cap, least: f64) -> BezPath {
    if cap == Cap::Butt {
        return twips;
    }
    dots_seen(twips.elements(), Affine::IDENTITY, least).map_or(twips, BezPath::from_vec)
}

/// `path` through `m`, in twips, with every dot in it `least` twips long (the reason: a path of one point may draw nothing): an
/// open figure that has a length and whose points all round to one point is a line of `least` twips along its direction, about its middle.
/// A figure of no length stays. `None` when the path has no dot.
fn dots_seen(path: &[PathEl], m: Affine, least: f64) -> Option<Vec<PathEl>> {
    let mut out: Vec<PathEl> = Vec::new();
    // The elements of `path` already in `out`, and the open figure: where its elements begin and where it starts.
    let (mut kept, mut from, mut start) = (0, 0, m * Point::ZERO);
    for i in 0..=path.len() {
        match path.get(i) {
            el @ (None | Some(PathEl::MoveTo(_))) => {
                if let Some([a, b]) = dot_ends(start, path.get(from..i).unwrap_or_default(), m, least) {
                    out.extend(path.get(kept..from).unwrap_or_default().iter().map(|&el| m * el));
                    out.extend([PathEl::MoveTo(a), PathEl::LineTo(b)]);
                    kept = i;
                }
                if let Some(&PathEl::MoveTo(p)) = el {
                    (from, start) = (i, m * p);
                }
            }
            // A closed figure is no dot. What follows it starts where it started.
            Some(PathEl::ClosePath) => from = i.saturating_add(1),
            Some(_) => {}
        }
    }
    if out.is_empty() {
        return None;
    }
    out.extend(path.get(kept..).unwrap_or_default().iter().map(|&el| m * el));
    Some(out)
}

/// The two ends a dot is drawn with: `els`, the elements of an open figure from `start` (twips), when the figure has a length and its points all
/// round to one; `None` otherwise.
fn dot_ends(start: Point, els: &[PathEl], m: Affine, least: f64) -> Option<[Point; 2]> {
    let home = rounded(start)?;
    let (mut low, mut high, mut toward) = (start, start, None);
    for el in els {
        let points = match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => [p, p, p],
            PathEl::QuadTo(a, p) => [a, p, p],
            PathEl::CurveTo(a, b, p) => [a, b, p],
            PathEl::ClosePath => return None,
        };
        for q in points.map(|p| m * p) {
            if rounded(q)? != home {
                return None;
            }
            low = Point::new(low.x.min(q.x), low.y.min(q.y));
            high = Point::new(high.x.max(q.x), high.y.max(q.y));
            if q != start {
                toward.get_or_insert(q);
            }
        }
    }
    let way = toward? - start;
    let half = way * (least / 2.0 / way.hypot());
    let ends = [low.midpoint(high) - half, low.midpoint(high) + half];
    ends.iter().all(|p| rounded(*p).is_some()).then_some(ends)
}

/// Hands `sink` the figures of `path` taken through `m` to twips and rounded. False, part way, when a coordinate is not finite or lies past
/// [`MAX_TWIPS`]: the path is then left out.
pub(crate) fn walk(path: impl IntoIterator<Item = PathEl>, m: Affine, sink: &mut impl FnMut(Step)) -> bool {
    let origin = m * Point::ZERO;
    let Some(mut start) = rounded(origin) else {
        return false;
    };
    let mut start_f = origin;
    let mut cur = origin;
    // Whether the figure's start has been handed over: it is, with the first segment after it.
    let mut started = false;
    for el in path {
        match el {
            PathEl::MoveTo(p) => {
                let q = m * p;
                let Some(r) = rounded(q) else {
                    return false;
                };
                (start, start_f, cur, started) = (r, q, q, false);
            }
            PathEl::LineTo(p) => {
                let q = m * p;
                let Some(r) = rounded(q) else {
                    return false;
                };
                if !started {
                    sink(Step::Start(start));
                    started = true;
                }
                sink(Step::Line(r));
                cur = q;
            }
            PathEl::QuadTo(a, p) => {
                let (qa, qp) = (m * a, m * p);
                // The cubic of the same shape: controls two thirds of the way from each end to the quadratic's control.
                let c1 = cur + (qa - cur) * (2.0 / 3.0);
                let c2 = qp + (qa - qp) * (2.0 / 3.0);
                let (Some(r1), Some(r2), Some(r3)) = (rounded(c1), rounded(c2), rounded(qp)) else {
                    return false;
                };
                if !started {
                    sink(Step::Start(start));
                    started = true;
                }
                sink(Step::Cubic(r1, r2, r3));
                cur = qp;
            }
            PathEl::CurveTo(a, b, p) => {
                let (qa, qb, qp) = (m * a, m * b, m * p);
                let (Some(r1), Some(r2), Some(r3)) = (rounded(qa), rounded(qb), rounded(qp)) else {
                    return false;
                };
                if !started {
                    sink(Step::Start(start));
                    started = true;
                }
                sink(Step::Cubic(r1, r2, r3));
                cur = qp;
            }
            PathEl::ClosePath => {
                if started {
                    sink(Step::Close);
                }
                // What follows a close without a move starts a new figure where this one started.
                started = false;
                cur = start_f;
            }
        }
    }
    true
}

/// The plan of `path` through `m`, or `None` when it is left out (a coordinate out of range).
pub(crate) fn plan(path: impl IntoIterator<Item = PathEl>, m: Affine) -> Option<Plan> {
    let mut plan = Plan { bbox: None, points: 0 };
    let ok = walk(path, m, &mut |s| match s {
        Step::Start(p) | Step::Line(p) => {
            plan.grow(p);
            plan.points = plan.points.saturating_add(1);
        }
        Step::Cubic(a, b, p) => {
            plan.grow(a);
            plan.grow(b);
            plan.grow(p);
            plan.points = plan.points.saturating_add(3);
        }
        Step::Close => {}
    });
    ok.then_some(plan)
}

/// A point in twips as an EMF+ point in `unit`, as an `f32`, when it is in range, as [`walk`] takes it.
// Holds a point to MAX_TWIPS.
#[expect(clippy::cast_possible_truncation, reason = "rounded() checks the point is within MAX_TWIPS, inside f32's finite range")]
fn float_point(q: Point, unit: Unit) -> Option<[f32; 2]> {
    rounded(q)?;
    Some([unit.of_twips(q.x) as f32, unit.of_twips(q.y) as f32])
}

/// The EMF+ points and types of `path` taken through `m` to twips, in `unit`, or `None` when a coordinate is left out,
/// as [`plan`](fn@plan)
/// leaves it out. A figure's start is `0x00`, a line's end `0x01`, each point of a cubic `0x03` (a quadratic raised to one,
/// raises it); the last point of a closed figure has `0x80` added, and a closed figure whose last segment is a line back to its start leaves
/// that point out, so the close draws that side. A figure that is only a start is left out.
pub(crate) fn floats(path: impl IntoIterator<Item = PathEl>, m: Affine, unit: Unit) -> Option<Floats> {
    let mut out = Floats::default();
    let origin = m * Point::ZERO;
    let (mut start, mut cur) = (origin, origin);
    // Where the figure being made starts in `out`, whether its start is in, and whether its last segment is a line.
    let (mut first, mut started, mut last_line) = (0usize, false, false);
    let begin = |out: &mut Floats, start: Point, started: &mut bool, first: &mut usize| -> Option<()> {
        if !*started {
            *first = out.pts.len();
            out.pts.push(float_point(start, unit)?);
            out.types.push(POINT_START);
            *started = true;
        }
        Some(())
    };
    for el in path {
        match el {
            PathEl::MoveTo(p) => {
                let q = m * p;
                float_point(q, unit)?;
                (start, cur, started, last_line) = (q, q, false, false);
            }
            PathEl::LineTo(p) => {
                let q = m * p;
                let f = float_point(q, unit)?;
                begin(&mut out, start, &mut started, &mut first)?;
                out.pts.push(f);
                out.types.push(POINT_LINE);
                (cur, last_line) = (q, true);
            }
            PathEl::QuadTo(a, p) => {
                let (qa, qp) = (m * a, m * p);
                let c1 = cur + (qa - cur) * (2.0 / 3.0);
                let c2 = qp + (qa - qp) * (2.0 / 3.0);
                let pts = [float_point(c1, unit)?, float_point(c2, unit)?, float_point(qp, unit)?];
                begin(&mut out, start, &mut started, &mut first)?;
                out.pts.extend_from_slice(&pts);
                out.types.extend_from_slice(&[POINT_BEZIER; 3]);
                (cur, last_line) = (qp, false);
            }
            PathEl::CurveTo(a, b, p) => {
                let (qa, qb, qp) = (m * a, m * b, m * p);
                let pts = [float_point(qa, unit)?, float_point(qb, unit)?, float_point(qp, unit)?];
                begin(&mut out, start, &mut started, &mut first)?;
                out.pts.extend_from_slice(&pts);
                out.types.extend_from_slice(&[POINT_BEZIER; 3]);
                (cur, last_line) = (qp, false);
            }
            PathEl::ClosePath => {
                if started {
                    // A last line back to the start is the close's own side; a figure left with only its start draws nothing.
                    if last_line && cur == start && out.pts.len() > first.saturating_add(1) {
                        out.pts.pop();
                        out.types.pop();
                    }
                    if out.pts.len() <= first.saturating_add(1) {
                        out.pts.truncate(first);
                        out.types.truncate(first);
                    } else if let Some(t) = out.types.last_mut() {
                        *t |= POINT_CLOSE;
                    }
                }
                // What follows a close without a move starts a new figure where this one started.
                (started, cur, last_line) = (false, start, false);
            }
        }
    }
    Some(out)
}

/// Whether `path` through `m` is one figure of straight lines that turns one way, once around: a convex polygon, which both fill rules fill
/// alike, so its EMF+ path is its own. A figure of fewer than three distinct points, or of points on one line, fills nothing by
/// either rule, and counts as one.
pub(crate) fn convex(path: &BezPath, m: Affine) -> bool {
    let mut pts: Vec<Point> = Vec::new();
    // Whether the figure has a segment, and whether it has ended (a close, or a start after its segments).
    let (mut segs, mut ended) = (false, false);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                if segs {
                    ended = true;
                } else {
                    pts.clear();
                    pts.push(m * p);
                }
            }
            PathEl::LineTo(p) => {
                if ended {
                    return false;
                }
                if pts.is_empty() {
                    pts.push(m * Point::ZERO);
                }
                segs = true;
                pts.push(m * p);
            }
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => return false,
            PathEl::ClosePath => ended |= segs,
        }
    }
    pts.dedup();
    while pts.len() > 1 && pts.first() == pts.last() {
        pts.pop();
    }
    let n = pts.len();
    if n < 3 {
        return true;
    }
    let (mut left, mut right, mut turned) = (false, false, 0.0f64);
    for i in 0..n {
        let (Some(a), Some(b), Some(c)) = (pts.get(i), pts.get((i + 1) % n), pts.get((i + 2) % n)) else {
            return false;
        };
        let (e1, e2) = (*b - *a, *c - *b);
        let cross = e1.cross(e2);
        let tolerance = 1.0e-12 * e1.hypot() * e2.hypot();
        if cross > tolerance {
            left = true;
        } else if cross < -tolerance {
            right = true;
        }
        turned += cross.atan2(e1.dot(e2));
    }
    if left && right {
        return false;
    }
    // On one line it fills nothing; otherwise once around, not a star that winds twice.
    !(left || right) || ((turned.abs() - std::f64::consts::TAU).abs() < 1.0e-6)
}

/// `path` taken through `m` (to twips), a copy.
pub(crate) fn in_twips(path: &BezPath, m: Affine) -> BezPath {
    if m == Affine::IDENTITY { path.clone() } else { m * path.clone() }
}

/// Writes `path` through `m` as a path bracket. The caller has planned it, so every coordinate is in range.
pub(crate) fn write(out: &mut Out, path: impl IntoIterator<Item = PathEl>, m: Affine) {
    out.simple(ty::BEGINPATH, &[]);
    let mut w = Writer { out, cur: [0, 0], curves: false, run: Vec::with_capacity(MAX_LINE_POINTS) };
    walk(path, m, &mut |s| w.step(s));
    w.flush();
    w.out.simple(ty::ENDPATH, &[]);
}

/// `area` (twips, closed figures) flattened to straight segments within `tolerance` (kurbo's `flatten`) and rounded to whole twips, then in
/// fixed bytes ([`fixed`]). At most `cap` points are kept as they come; past it the answer is [`Outline::TooMany`].
pub(crate) fn outline(area: &BezPath, tolerance: f64, cap: u64) -> Outline {
    flattened(area, tolerance, cap).0
}

/// [`outline`], and how many steps (points and closes) flattening gave.
fn flattened(area: &BezPath, tolerance: f64, cap: u64) -> (Outline, u64) {
    let mut figures: Vec<Vec<[i32; 2]>> = Vec::new();
    let mut cur: Vec<[i32; 2]> = Vec::new();
    let mut count = 0u64;
    let mut steps = 0u64;
    let mut failed: Option<Outline> = None;
    // Flattening is asked for no element past the one that failed: `kurbo::flatten` takes them one at a time and subdivides each as it comes.
    let stopped = std::cell::Cell::new(false);
    kurbo::flatten(area.iter().take_while(|_| !stopped.get()), tolerance, |el| {
        steps = steps.saturating_add(1);
        if failed.is_some() {
            return;
        }
        let p = match el {
            PathEl::MoveTo(p) => {
                if !cur.is_empty() {
                    figures.push(std::mem::take(&mut cur));
                }
                p
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => p,
            PathEl::ClosePath => {
                if !cur.is_empty() {
                    figures.push(std::mem::take(&mut cur));
                }
                return;
            }
        };
        let Some(r) = rounded(p) else {
            failed = Some(Outline::OutOfRange);
            stopped.set(true);
            return;
        };
        count = count.saturating_add(1);
        if count > cap {
            failed = Some(Outline::TooMany);
            stopped.set(true);
            return;
        }
        cur.push(r);
    });
    if let Some(why) = failed {
        return (why, steps);
    }
    if !cur.is_empty() {
        figures.push(cur);
    }
    (Outline::Figures(fixed(figures)), steps)
}

/// Twice the signed area of a figure of whole twips (the shoelace sum): positive when it runs clockwise on the page, y down.
pub(crate) fn area2(f: &[[i32; 2]]) -> i128 {
    let n = f.len();
    let mut sum = 0i128;
    for (i, a) in f.iter().enumerate() {
        let b = f.get((i + 1) % n.max(1)).copied().unwrap_or(*a);
        sum += i128::from(a[0]) * i128::from(b[1]) - i128::from(b[0]) * i128::from(a[1]);
    }
    sum
}

/// Whether `b` lies on the straight line through `a` and `c`, exactly.
fn collinear(a: [i32; 2], b: [i32; 2], c: [i32; 2]) -> bool {
    let (dx1, dy1) = (i128::from(b[0]) - i128::from(a[0]), i128::from(b[1]) - i128::from(a[1]));
    let (dx2, dy2) = (i128::from(c[0]) - i128::from(b[0]), i128::from(c[1]) - i128::from(b[1]));
    dx1 * dy2 == dy1 * dx2
}

/// A closed figure with every point equal to the one before it (round the figure) dropped, and every point on the line through its two
/// neighbours dropped, until none is left to drop; empty when fewer than 3 points are left.
pub(crate) fn reduced(pts: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut out: Vec<[i32; 2]> = Vec::with_capacity(pts.len());
    for &p in pts {
        loop {
            if out.last() == Some(&p) {
                break;
            }
            match out.len().checked_sub(2).and_then(|k| out.get(k..)) {
                Some([a, b]) if collinear(*a, *b, p) => {
                    out.pop();
                }
                _ => {
                    out.push(p);
                    break;
                }
            }
        }
    }
    // The seam: the last point against the first, and the first against its two neighbours.
    let mut first = 0usize;
    loop {
        let live = out.get(first..).unwrap_or_default();
        let (&[a, b, _, ..], &[.., y, z]) = (live, live) else {
            return Vec::new();
        };
        if z == a || collinear(y, z, a) {
            out.pop();
        } else if collinear(z, a, b) {
            first += 1;
        } else {
            break;
        }
    }
    out.drain(..first);
    out
}

/// The point of least y, and of least x among those: where a figure starts.
fn least(f: &[[i32; 2]]) -> usize {
    let mut at = 0usize;
    for (i, p) in f.iter().enumerate() {
        if let Some(q) = f.get(at)
            && (p[1], p[0]) < (q[1], q[0])
        {
            at = i;
        }
    }
    at
}

/// The order of figures: by their first points, y then x, then by their points.
fn by_first(a: &[[i32; 2]], b: &[[i32; 2]]) -> std::cmp::Ordering {
    let key = |f: &[[i32; 2]]| f.first().map(|p| (p[1], p[0]));
    key(a).cmp(&key(b)).then_with(|| a.cmp(b))
}

/// The fixed bytes of an outline: each figure [`reduced`] (one left with fewer than 3 points dropped) and started at its point of
/// least y, then x; every figure reversed (its start kept first) when the figure of the largest area runs counterclockwise on the page, so
/// outer edges run clockwise and holes counterclockwise, which changes the area neither fill rule fills; the figures in the order of their
/// first points.
pub(crate) fn fixed(figures: Vec<Vec<[i32; 2]>>) -> Vec<Vec<[i32; 2]>> {
    let mut out: Vec<Vec<[i32; 2]>> = figures
        .iter()
        .map(|f| reduced(f.as_slice()))
        .filter(|f| f.len() >= 3)
        .map(|mut f| {
            let at = least(&f);
            f.rotate_left(at);
            f
        })
        .collect();
    out.shared_sort_by(|a, b| by_first(a, b));
    let mut largest: Option<(i128, i128)> = None;
    for f in &out {
        let a = area2(f);
        if largest.is_none_or(|(m, _)| a.abs() > m) {
            largest = Some((a.abs(), a));
        }
    }
    if largest.is_some_and(|(_, a)| a < 0) {
        for f in &mut out {
            if let Some(rest) = f.get_mut(1..) {
                rest.reverse();
            }
        }
        out.shared_sort_by(|a, b| by_first(a, b));
    }
    out
}

/// The figures of an outline as a path in twips: each a start, its lines and a close.
pub(crate) fn of_figures(figures: &[Vec<[i32; 2]>]) -> BezPath {
    let mut p = BezPath::new();
    for f in figures {
        for (i, q) in f.iter().enumerate() {
            let q = Point::new(f64::from(q[0]), f64::from(q[1]));
            if i == 0 {
                p.move_to(q);
            } else {
                p.line_to(q);
            }
        }
        p.close_path();
    }
    p
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/path/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/emf/src/path/kani_k10.rs"]
mod kani_k10;
