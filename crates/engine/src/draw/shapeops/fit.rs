//! Fit Curve's refit (SHAPEOPS-FITCURVE; `docs/commands/draw.md` "Offset and Fit Curve"): fewer segments within a tolerance, for the runs
//! of a shape.
//!
//! `craft_pathops::simplify_with` fits cubics and lines to a path within a tolerance, keeping the ends of each run, and makes no arcs. So with
//! `Args::DO_CIRCLES` [`arcs`] first writes each stretch a circular arc follows as one `ArcTo`: at least five points, at most 256 segments and half a
//! circle, bowing more than the tolerance. `Args::ABRUPT` keeps the corners over 30 degrees, and `Args::PERIODIC` gives a closed run with
//! no arc as a loop started at its first corner. A run is replaced only when that makes it smaller, so a tolerance of 0 changes nothing. Every
//! stretch of every shape goes to the library as a subpath of one path ([`align`] hands each result back), and looking for arcs charges each point to
//! `steps`, refused past [`STEPS`].

use craft_geom::PathData;
use craft_pathops::{SimplifyOptions, simplify_with};
use kurbo::{BezPath, PathEl, Point, Vec2};

use super::Args;
use super::MERGE;
use super::runs::{Run, Seg, arc_circle, bow_through, runs_of};
use crate::draw::Problem;

/// The most points a Fit Curve looks at while it looks for arcs (SHAPEOPS-CAPS): each is some tens of nanoseconds.
pub(super) const STEPS: u64 = 40_000_000;

/// The most segments one arc stands for.
const MAX_ARC_SEGMENTS: usize = 256;

/// The fewest points an arc is looked for in: four lines are five points, and a cubic is nine.
const MIN_POINTS: usize = 5;

/// How many points a cubic is looked at in.
const SAMPLES: usize = 8;

/// The share of the tolerance an arc may use: the rest is for the cubics between the points looked at.
const ARC_SHARE: f64 = 0.95;

/// The turn at which the library keeps a corner when the flag asks for it.
const CORNER_DEGREES: f64 = 30.0;

/// What a fit is asked for.
#[derive(Clone, Copy, Debug)]
pub(super) struct Options {
    pub tolerance: f64,
    pub flags: u32,
}

/// What looking for an arc through some points found.
#[derive(Debug, PartialEq)]
enum Looked {
    /// The arc through them bows no more than the tolerance: a line follows the points as well, and more points may bend it further.
    Flat,
    /// No arc follows the points: not within the tolerance, not the way round, or more than half a circle. More points will not make one.
    Not,
    /// The arc, as an `ArcTo`.
    Arc(Seg),
}

/// A stretch of a run, by the numbers of its segments, kept as it is for the library or made an arc.
#[derive(Debug, PartialEq)]
enum Item {
    Plain { from: usize, to: usize },
    Arc { from: usize, to: usize, seg: Seg },
}

/// What looking for an arc from one segment of a run found.
struct Found {
    /// The longest arc that starts there, if there is one: where it ends (the number of the segment after it) and the `ArcTo`.
    best: Option<(usize, Seg)>,
    /// How many segments were looked at.
    looked_at: usize,
    /// Whether every stretch looked at was flat (a line follows it as well as an arc), to the end of what was looked at.
    flat_throughout: bool,
}

/// One stretch of a run that goes to the library: where it came from and what it is.
struct Job {
    /// The run it is a stretch of, and the place among that run's items.
    run: usize,
    item: usize,
    /// The stretch as a run of its own: the segments from `from` to `to` of the run, starting where the one before them ended.
    sub: Run,
    /// Whether the stretch is the whole of a closed run that is fitted as a loop (`Args::PERIODIC`): given to the library with its close.
    closed_loop: bool,
}

impl Options {
    fn has(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }
}

fn charge(steps: &mut u64, n: usize) -> Result<(), Problem> {
    *steps = steps.checked_sub(n as u64).ok_or_else(|| {
        Problem::failed(format!(
            "Fit Curve would look at more than {STEPS} points for circles: the shapes are too big for that flag, and the command is refused"
        ))
    })?;
    Ok(())
}

/// The points a segment is looked at in, after `from`: its end for a line, eight for a cubic.
#[expect(clippy::cast_precision_loss, reason = "SAMPLES is 8, exact in f64")]
fn sample(from: Point, seg: &Seg) -> Vec<Point> {
    match *seg {
        Seg::Line(p) => vec![p],
        Seg::Cubic(a, b, p) => {
            let c = kurbo::CubicBez::new(from, a, b, p);
            (1..=SAMPLES).map(|k| kurbo::ParamCurve::eval(&c, k as f64 / SAMPLES as f64)).collect()
        }
        // The runs the reading gives have no arcs: one is no part of an arc.
        Seg::Arc { to, .. } => vec![to],
    }
}

fn sagitta(chord: f64, radius: f64) -> Option<f64> {
    let half = chord / 2.0;
    (half <= radius).then(|| radius - (radius * radius - half * half).sqrt())
}

/// The arc through the first of `points`, the last and the one halfway along them, if every point is within the tolerance of it and it turns no more than half a circle
/// the one way.
///
/// Telling that the arc is flat costs a few steps and is not charged; checking the points against an arc that is not costs one for each point, and is charged to `steps`
/// first.
fn arc_through(points: &[Point], tolerance: f64, steps: &mut u64) -> Result<Looked, Problem> {
    let (Some(&first), Some(&last), Some(&middle)) = (points.first(), points.last(), points.get(points.len() / 2)) else { return Ok(Looked::Not) };
    // No chord (the first point is the last) divides by nothing below: a number that is not one, which is not within the tolerance, and `bow_through` gives no arc.
    let chord = last - first;
    let reach = chord.hypot();
    // The middle point's distance from the chord: a stretch whose middle is within the tolerance of its chord is flat, told without the circle through the three points,
    // which for three that are nearly in a line is a circle of a huge radius whose numbers are noise.
    if (middle - first).cross(chord).abs() / reach <= tolerance {
        return Ok(Looked::Flat);
    }
    let Some(bow) = bow_through(first, last, middle) else { return Ok(Looked::Not) };
    if bow.abs() <= tolerance {
        return Ok(Looked::Flat);
    }
    charge(steps, points.len())?;
    Ok(match round_the_arc(points, tolerance, first, last, bow) {
        Some(arc) => Looked::Arc(arc),
        None => Looked::Not,
    })
}

/// The checks of [`arc_through`] on the arc `first`, `last`, `bow`.
fn round_the_arc(points: &[Point], tolerance: f64, first: Point, last: Point, bow: f64) -> Option<Seg> {
    let (centre, radius, _, sweep) = arc_circle(first, last, bow)?;
    if sweep.abs() > std::f64::consts::PI + 1.0e-9 {
        return None;
    }
    let slack = 2.0 * tolerance / radius;
    // The point looked at before this one, how far it is from the circle and the angle it is at round the circle's centre.
    let mut before: Option<(Point, f64, f64)> = None;
    for &p in points {
        let off = ((p - centre).hypot() - radius).abs();
        let angle = (p.y - centre.y).atan2(p.x - centre.x);
        if let Some((q, q_off, from)) = before {
            // The farthest the chord from one point to the next is from the arc: how far the points are from the circle, and the bulge of the arc between them.
            if off.max(q_off) + sagitta(p.distance(q), radius)? > ARC_SHARE * tolerance {
                return None;
            }
            // The way round is the sweep's, within what the tolerance allows for a point that is off the circle.
            let mut delta = angle - from;
            while delta > std::f64::consts::PI {
                delta -= std::f64::consts::TAU;
            }
            while delta <= -std::f64::consts::PI {
                delta += std::f64::consts::TAU;
            }
            if delta * sweep.signum() < -slack {
                return None;
            }
        }
        before = Some((p, off, angle));
    }
    // The points keep to the arc's side of the circle and run the way it runs, each step small (a chord bulges by more than the tolerance past a small angle): what they
    // turn through is the arc's sweep, and no more.
    Some(Seg::Arc { to: last, bow })
}

fn longest_arc(run: &Run, starts: &[Point], pos: usize, tolerance: f64, steps: &mut u64) -> Result<Found, Problem> {
    let mut points: Vec<Point> = vec![*starts.get(pos).ok_or_else(|| Problem::failed("a run lost a point"))?];
    let mut found = Found { best: None, looked_at: 0, flat_throughout: true };
    let end = run.segs.len().min(pos.saturating_add(MAX_ARC_SEGMENTS));
    for k in pos..end {
        let (Some(seg), Some(from)) = (run.segs.get(k), starts.get(k)) else { break };
        if matches!(seg, Seg::Arc { .. }) {
            found.flat_throughout = false;
            break;
        }
        let more = sample(*from, seg);
        charge(steps, more.len())?;
        points.extend(more);
        found.looked_at += 1;
        if points.len() < MIN_POINTS {
            continue;
        }
        match arc_through(&points, tolerance, steps)? {
            Looked::Arc(arc) => {
                found.best = Some((k + 1, arc));
                found.flat_throughout = false;
            }
            Looked::Flat => {}
            Looked::Not => {
                found.flat_throughout = false;
                break;
            }
        }
    }
    Ok(found)
}

/// The run cut into stretches that arcs follow and stretches that do not.
fn arcs(run: &Run, tolerance: f64, steps: &mut u64) -> Result<Vec<Item>, Problem> {
    let m = run.segs.len();
    let mut starts: Vec<Point> = Vec::with_capacity(m + 1);
    starts.push(run.start);
    starts.extend(run.segs.iter().map(Seg::end));
    let (mut items, mut plain_from, mut pos) = (Vec::new(), 0_usize, 0_usize);
    while pos < m {
        charge(steps, 1)?;
        let found = longest_arc(run, &starts, pos, tolerance, steps)?;
        match found.best {
            Some((to, seg)) => {
                if plain_from < pos {
                    items.push(Item::Plain { from: plain_from, to: pos });
                }
                items.push(Item::Arc { from: pos, to, seg });
                (pos, plain_from) = (to, to);
            }
            // A stretch that is flat all the way is flat from the places just after it too: the next place looked at is half way along it, so that a straight run of
            // a hundred thousand segments costs a few hundred looks of 256 and not a hundred thousand.
            None if found.flat_throughout => pos = pos.saturating_add((found.looked_at / 2).max(1)),
            None => pos = pos.saturating_add(1),
        }
    }
    if plain_from < m {
        items.push(Item::Plain { from: plain_from, to: m });
    }
    Ok(items)
}

/// The stretches to fit: one for each plain item of two segments or more (a stretch of one segment cannot be made of fewer).
fn jobs_of(runs: &[Run], items: &[Vec<Item>], o: &Options) -> Vec<Job> {
    let mut jobs = Vec::new();
    for (k, (run, its)) in runs.iter().zip(items).enumerate() {
        let loop_of_all = its.len() == 1 && run.closed() && o.has(Args::PERIODIC);
        for (n, item) in its.iter().enumerate() {
            let Item::Plain { from, to } = item else { continue };
            if to.saturating_sub(*from) < 2 {
                continue;
            }
            let start = if *from == 0 { run.start } else { run.segs.get(from - 1).map_or(run.start, Seg::end) };
            let segs = run.segs.get(*from..*to).unwrap_or_default().to_vec();
            jobs.push(Job { run: k, item: n, sub: Run { start, segs }, closed_loop: loop_of_all });
        }
    }
    jobs
}

/// Whether the library's `result` is the answer for the stretch `job`: an open stretch is given back with its two ends, and a loop as a closed run (which starts at its first
/// corner, so its start is not the stretch's).
fn is_answer(job: &Job, result: &Run) -> bool {
    if job.closed_loop { result.closed() } else { result.start.distance(job.sub.start) <= MERGE && result.end().distance(job.sub.end()) <= MERGE }
}

/// Hands each result of the library to the stretch it fits, in order: the library gives the subpaths back in the order it was given them, a stretch it dropped has no
/// result (it stays as it was), and a result that is not the next stretch's is not taken for it. `None` for a stretch with no result.
fn align(jobs: &[Job], results: Vec<Run>) -> Vec<Option<Run>> {
    let mut next = results.into_iter().peekable();
    jobs.iter()
        .map(|job| match next.peek() {
            Some(result) if is_answer(job, result) => next.next(),
            _ => None,
        })
        .collect()
}

/// The first way of `candidates` that goes somewhere, or none.
fn first_way(candidates: &[Vec2]) -> Vec2 {
    candidates.iter().copied().find(|v| v.hypot() > 0.0).unwrap_or(Vec2::ZERO)
}

/// A loop's path started at its first corner, the first point where it turns by more than `corner` degrees: the library keeps the start of a closed path as a vertex, so
/// that a loop given from a corner, which is a vertex anyway, has no vertex at its seam that it does not have elsewhere. The path as it is when its start is a corner or it
/// has none. (A run's path has lines and cubics only.)
fn from_first_corner(path: &BezPath, corner: f64) -> BezPath {
    let els = path.elements();
    let Some(PathEl::MoveTo(start)) = els.first().copied() else { return path.clone() };
    let segs = els.get(1..).unwrap_or_default();
    // Where each segment starts, the way it leaves from there and the way it arrives at its end.
    let mut ways: Vec<(Point, Vec2, Vec2)> = Vec::with_capacity(segs.len());
    let mut from = start;
    for el in segs {
        let (leave, arrive, to) = match *el {
            PathEl::LineTo(p) => (p - from, p - from, p),
            PathEl::CurveTo(a, b, p) => (first_way(&[a - from, b - from, p - from]), first_way(&[p - b, p - a, p - from]), p),
            _ => return path.clone(),
        };
        ways.push((from, leave, arrive));
        from = to;
    }
    let n = ways.len();
    // The turn at the start of segment `k`, from the way the one before it (the last, at the seam) arrives.
    let turns_at = |k: usize| {
        let (Some(&(_, leave, _)), Some(&(_, _, arrive))) = (ways.get(k), ways.get((k + n - 1) % n.max(1))) else { return false };
        arrive.cross(leave).atan2(arrive.dot(leave)).abs().to_degrees() > corner
    };
    if n < 2 || turns_at(0) {
        return path.clone();
    }
    let Some((k, &(at, _, _))) = ways.iter().enumerate().skip(1).find(|&(k, _)| turns_at(k)) else { return path.clone() };
    let mut out = BezPath::new();
    out.move_to(at);
    for el in segs.get(k..).unwrap_or_default().iter().chain(segs.get(..k).unwrap_or_default()) {
        out.push(*el);
    }
    out
}

/// The library's fit of every stretch at once, each given as a subpath of one path: what it made of each (`None` where it gave nothing for it).
fn library(jobs: &[Job], o: &Options) -> Vec<Option<Run>> {
    if jobs.is_empty() {
        return Vec::new();
    }
    let corner = if o.has(Args::ABRUPT) { CORNER_DEGREES } else { 180.0 };
    let mut all = BezPath::new();
    for job in jobs {
        // A loop is given from its first corner and with its close: the library then fits it as a loop whose seam is that corner. A run that is not fitted as a loop is
        // given as an open path that ends where it began, whose two ends are vertices.
        if job.closed_loop {
            all.extend(from_first_corner(&job.sub.path(), corner).elements().iter().copied());
            all.close_path();
        } else {
            all.extend(job.sub.path().elements().iter().copied());
        }
    }
    let opts = SimplifyOptions { tolerance: o.tolerance, corner_angle_deg: corner, ..SimplifyOptions::default() };
    align(jobs, runs_of(&simplify_with(&PathData::from_bezpath(&all), &opts).to_bezpath()))
}

/// The runs fitted, each `Some` where the fit made it smaller. `steps` is the budget of the points looked at for arcs; the library's own work grows with the points of
/// the whole call.
pub(super) fn fit(runs: &[Run], o: &Options, steps: &mut u64) -> Result<Vec<Option<Run>>, Problem> {
    if o.tolerance <= 0.0 {
        return Ok(vec![None; runs.len()]);
    }
    let mut items: Vec<Vec<Item>> = Vec::with_capacity(runs.len());
    for run in runs {
        items.push(if run.segs.is_empty() {
            Vec::new()
        } else if o.has(Args::DO_CIRCLES) {
            arcs(run, o.tolerance, steps)?
        } else {
            vec![Item::Plain { from: 0, to: run.segs.len() }]
        });
    }
    let jobs = jobs_of(runs, &items, o);
    let mut results: Vec<Option<Run>> = library(&jobs, o);
    // The stretches' answers by the run and item they are for.
    let mut by_place: std::collections::HashMap<(usize, usize), Option<Run>> = std::collections::HashMap::with_capacity(jobs.len());
    for (job, answer) in jobs.iter().zip(results.drain(..)) {
        by_place.insert((job.run, job.item), answer);
    }
    let mut out = Vec::with_capacity(runs.len());
    for (k, (run, its)) in runs.iter().zip(&items).enumerate() {
        let loop_of_all = its.len() == 1 && run.closed() && o.has(Args::PERIODIC);
        let mut fitted = Run { start: run.start, segs: Vec::new() };
        let mut any_arc = false;
        for (n, item) in its.iter().enumerate() {
            match item {
                Item::Arc { seg, .. } => {
                    fitted.segs.push(*seg);
                    any_arc = true;
                }
                Item::Plain { from, to } => {
                    let original = run.segs.get(*from..*to).unwrap_or_default();
                    match by_place.remove(&(k, n)) {
                        Some(Some(better)) if better.segs.len() < original.len() => {
                            if loop_of_all {
                                fitted.start = better.start;
                            }
                            fitted.segs.extend(better.segs);
                        }
                        _ => fitted.segs.extend(original.iter().copied()),
                    }
                }
            }
        }
        let smaller = fitted.segs.len() < run.segs.len() || any_arc;
        out.push((smaller && fitted.segs != run.segs).then_some(fitted));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/fit/tests.rs"]
mod tests;
