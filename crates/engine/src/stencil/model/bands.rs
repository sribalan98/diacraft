//! **Bands**: the closed outlines of the area that strokes of one width cover. A master whose line is off (`LinePattern` 0) shows a figure drawn by lines only
//! where the lines are filled areas. The outlines are those of the union of the areas, so that under the renderer's even-odd rule they fill what the strokes
//! cover, crossings included. The work is sums, products and square roots, so that a stencil file holds the same digits on every machine.

use std::iter::once;

use craft_geom::{FillRule, PathData};
use craft_pathops::try_unite_all_with;
use kurbo::{BezPath, PathEl};

/// The cosine of the widest step of a curve, 15 degrees: a quarter turn is eight steps.
const WIDEST_STEP: f64 = 0.965_925_826_289_068_3;
/// The precision of the union, in inches.
const PRECISION: f64 = 1.0e-6;
/// Places nearer than this are one place.
const SAME: f64 = 1.0e-9;

/// How an open line ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Ends {
    /// With a half disc past the end.
    Round,
    /// Square across the line at the end.
    Flat,
}

/// A figure: areas, filled by the even-odd rule among themselves, and lines that are to be bands.
#[derive(Debug, Default)]
pub(in crate::stencil) struct Drawing {
    areas: Vec<Vec<At>>,
    lines: Vec<Vec<At>>,
}

/// A place in a figure, in inches.
pub(in crate::stencil) type At = (f64, f64);

impl Drawing {
    /// Adds a filled area, closed from its last place to its first.
    pub(in crate::stencil) fn area(&mut self, places: Vec<At>) {
        self.areas.push(places);
    }

    /// Adds a line through `places`; it is closed where it ends where it began.
    pub(in crate::stencil) fn line(&mut self, places: Vec<At>) {
        self.lines.push(places);
    }

    /// The closed outlines of the union of the areas and of every line as a band `width` wide: a run of places each, whose first is not said again.
    pub(in crate::stencil) fn outlines(&self, width: f64, ends: Ends) -> Vec<Vec<At>> {
        let mut pieces = Vec::new();
        for line in &self.lines {
            band(line, width * 0.5, ends, &mut pieces);
        }
        let areas = closed(&self.areas);
        let pieces: Vec<PathData> = pieces.into_iter().map(|piece| closed(&[piece])).collect();
        let inputs: Vec<(&PathData, FillRule)> =
            once((&areas, FillRule::EvenOdd)).chain(pieces.iter().map(|piece| (piece, FillRule::NonZero))).collect();
        try_unite_all_with(&inputs, PRECISION).map(|union| runs(&union.to_bezpath())).unwrap_or_default()
    }
}

/// The circle's arc from `from` through `via` to `to`, as places at most 15 degrees apart; the three places alone where they are on a line.
pub(in crate::stencil) fn arc(from: At, via: At, to: At) -> Vec<At> {
    let (a, b) = (sub(via, from), sub(to, from));
    let turn = cross(a, b);
    if turn.abs() <= SAME * SAME {
        return vec![from, via, to];
    }
    let (aa, bb) = (dot(a, a), dot(b, b));
    let centre = add(from, ((b.1 * aa - a.1 * bb) / (2.0 * turn), (a.0 * bb - b.0 * aa) / (2.0 * turn)));
    let mut out = vec![from];
    sweep(&mut out, centre, (from, via), turn.signum(), 0);
    sweep(&mut out, centre, (via, to), turn.signum(), 0);
    out
}

/// [`arc`] of an ellipse whose axes are along the figure's, with the half axes `rx` and `ry`.
pub(in crate::stencil) fn ellipse_arc(from: At, via: At, to: At, (rx, ry): (f64, f64)) -> Vec<At> {
    if rx <= SAME || ry <= SAME {
        return vec![from, via, to];
    }
    let k = rx / ry;
    let round = |p: At| (p.0, p.1 * k);
    arc(round(from), round(via), round(to)).into_iter().map(|p| (p.0, p.1 / k)).collect()
}

/// The ellipse about `centre` with the half axes `rx` and `ry`, ending where it began.
pub(in crate::stencil) fn ellipse(centre: At, (rx, ry): (f64, f64)) -> Vec<At> {
    let mut circle = vec![(1.0, 0.0)];
    sweep(&mut circle, (0.0, 0.0), ((1.0, 0.0), (-1.0, 0.0)), 1.0, 0);
    sweep(&mut circle, (0.0, 0.0), ((-1.0, 0.0), (1.0, 0.0)), 1.0, 0);
    circle.into_iter().map(|p| (centre.0 + rx * p.0, centre.1 + ry * p.1)).collect()
}

/// Adds the places of the arc about `centre` from the first of `ends` (left out) to the second, turning anticlockwise where `turn` is positive.
fn sweep(out: &mut Vec<At>, centre: At, ends: (At, At), turn: f64, halved: u8) {
    let (from, to) = ends;
    let (u, v) = (sub(from, centre), sub(to, centre));
    let radius = length(u);
    let (Some(u), Some(v)) = (unit(u), unit(v)) else {
        out.push(to);
        return;
    };
    let ahead = turn * cross(u, v);
    // A step that is short enough, or no step at all.
    if halved > 8 || (dot(u, v) >= WIDEST_STEP && ahead > -SAME) {
        out.push(to);
        return;
    }
    // The middle of the arc: between the two radii for less than half a turn, opposite them for more, and a quarter turn on for half a turn.
    let sum = add(u, v);
    let middle = match unit(sum).filter(|_| length(sum) > 1.0e-6) {
        Some(between) if ahead >= 0.0 => between,
        Some(between) => (-between.0, -between.1),
        None => (-turn * u.1, turn * u.0),
    };
    let middle = add(centre, scale(middle, radius));
    sweep(out, centre, (from, middle), turn, halved + 1);
    sweep(out, centre, (middle, to), turn, halved + 1);
}

/// Adds the convex pieces that cover the band of `line`, `half` wide on each side: a rectangle along each step, a fan at each bend and, for round ends, a half
/// disc at each end. A line that ends where it began has a bend there and no end.
fn band(line: &[At], half: f64, ends: Ends, pieces: &mut Vec<Vec<At>>) {
    let mut places: Vec<At> = Vec::with_capacity(line.len());
    for &p in line {
        if places.last().is_none_or(|q| length(sub(p, *q)) > SAME) {
            places.push(p);
        }
    }
    let is_closed = places.len() > 2 && places.first().zip(places.last()).is_some_and(|(a, b)| length(sub(*a, *b)) <= SAME);
    if is_closed {
        places.pop();
    }
    let after = places.iter().skip(1).chain(places.first().filter(|_| is_closed));
    let steps: Vec<(At, At, At)> = places.iter().zip(after).filter_map(|(&p, &q)| unit(sub(q, p)).map(|d| (p, q, d))).collect();
    let (Some(&first), Some(&last)) = (steps.first(), steps.last()) else {
        if let (Some(&p), Ends::Round) = (places.first(), ends) {
            pieces.push(ellipse(p, (half, half)));
        }
        return;
    };
    for &(p, q, d) in &steps {
        let n = scale(left(d), half);
        pieces.push(vec![sub(p, n), sub(q, n), add(q, n), add(p, n)]);
    }
    let bends = steps.iter().zip(steps.iter().skip(1)).map(|(before, after)| (after.0, before.2, after.2));
    for (at, into, out) in bends.chain(is_closed.then_some((first.0, last.2, first.2))) {
        fan(at, into, out, half, pieces);
    }
    if !is_closed && ends == Ends::Round {
        cap(first.0, scale(first.2, -1.0), half, pieces);
        cap(last.1, last.2, half, pieces);
    }
}

/// Fills the outer side of the bend at `at`, where a line that comes along `into` leaves along `out`.
fn fan(at: At, into: At, out: At, half: f64, pieces: &mut Vec<Vec<At>>) {
    let turn = cross(into, out);
    if turn.abs() <= SAME {
        // Straight on needs nothing; straight back is an end.
        if dot(into, out) < 0.0 {
            cap(at, into, half, pieces);
        }
        return;
    }
    let outer = if turn > 0.0 { -half } else { half };
    let from = add(at, scale(left(into), outer));
    let to = add(at, scale(left(out), outer));
    let mut piece = vec![at, from];
    sweep(&mut piece, at, (from, to), turn.signum(), 0);
    pieces.push(piece);
}

/// The half disc past the end `at` of a line that arrives along `along`.
fn cap(at: At, along: At, half: f64, pieces: &mut Vec<Vec<At>>) {
    let n = scale(left(along), half);
    pieces.push(arc(add(at, n), add(at, scale(along, half)), sub(at, n)));
}

/// One path of closed runs.
fn closed(runs: &[Vec<At>]) -> PathData {
    let mut path = BezPath::new();
    for run in runs {
        let mut places = run.iter();
        let Some(&first) = places.next() else { continue };
        path.move_to(first);
        for &p in places {
            path.line_to(p);
        }
        path.close_path();
    }
    PathData::from_bezpath(&path)
}

/// The closed runs of a path of straight lines.
fn runs(path: &BezPath) -> Vec<Vec<At>> {
    let mut out: Vec<Vec<At>> = Vec::new();
    for element in path.elements() {
        let p = match *element {
            PathEl::MoveTo(p) => {
                out.push(Vec::new());
                p
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => p,
            PathEl::ClosePath => continue,
        };
        if let Some(run) = out.last_mut() {
            run.push((p.x, p.y));
        }
    }
    for run in &mut out {
        // A run that returns to its start says it twice.
        if run.len() > 1 && run.first().zip(run.last()).is_some_and(|(a, b)| length(sub(*a, *b)) <= PRECISION) {
            run.pop();
        }
    }
    out.retain(|run| run.len() > 2);
    out
}

fn add(a: At, b: At) -> At {
    (a.0 + b.0, a.1 + b.1)
}

fn sub(a: At, b: At) -> At {
    (a.0 - b.0, a.1 - b.1)
}

fn scale(a: At, k: f64) -> At {
    (a.0 * k, a.1 * k)
}

fn dot(a: At, b: At) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

fn cross(a: At, b: At) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

/// The direction a quarter turn anticlockwise from `a`.
fn left(a: At) -> At {
    (-a.1, a.0)
}

fn length(a: At) -> f64 {
    dot(a, a).sqrt()
}

/// `a` at length 1; `None` for no direction.
fn unit(a: At) -> Option<At> {
    let n = length(a);
    (n > SAME).then(|| scale(a, 1.0 / n))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/bands/tests.rs"]
mod tests;
