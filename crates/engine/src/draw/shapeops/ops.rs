//! The path work: the areas operands fill, laid together by `craft-pathops`, and what it refuses (SHAPEOPS-CAPS).
//!
//! Everything here takes and gives `kurbo::BezPath`s, in a frame the caller chose near the origin, and knows nothing of a document; the library works on craft-geom's
//! `PathData`, which each call converts to and from. The library's own limits hold (its `Limits` defaults, never raised, and its README's "Known limits"); each call is
//! a checked form, so that a refusal reaches the person in words and does not come back as an empty result that looks like "nothing is left". The reading in
//! [`super::operand`] keeps what goes in well inside those limits.
//!
//! **Fill rules.** An operand's fill is the rings of its sections that take the fill together, filled by the odd-crossings rule, so each goes in with
//! [`FillRule::EvenOdd`]. The library's contours come back counter-clockwise for an outer boundary and clockwise for a hole, which [`super::rows::clean`] checks.

use craft_geom::{FillRule, PathData};
use craft_pathops::{
    Limits, MAX_CROSSINGS, MAX_SWEEP_WORK, PathOpsError, PathfinderOp, Shape, try_pathfinder_checked, try_split_at_crossings, try_unite_all_with,
};
use kurbo::{BezPath, ParamCurve, PathEl, PathSeg, Point, Rect, Shape as _, Vec2};

use super::offset::SCALE;
use super::runs::{Run, runs_of};
use super::{MERGE, PRECISION, touch};
use crate::draw::Problem;

/// The key a cutting line has in a Divide, which no operand has: the faces it covers (none, it fills nothing) would be keyed by it.
const CUT: u64 = u64::MAX;

/// What a refusal of the library is in words.
pub(super) fn refusal(error: PathOpsError) -> Problem {
    let why = match error {
        PathOpsError::TooComplex => {
            "the shapes have too many path elements, or their edges cross or meet in too many places, to be worked on in bounded time (the limits of the path library)"
        }
        PathOpsError::Degenerate => "the shapes are too degenerate to combine (coordinates too large for the sweep, or a shape it cannot take)",
        PathOpsError::NonFinite => "a shape's geometry holds a number that is not finite",
        PathOpsError::OpenPath => "a path of the shapes could not be closed",
    };
    Problem::failed(why)
}

/// The path library's limits for a call given `work` of its sweep, at most its own limit for one call: its defaults, with that work and the same share of its limit on the
/// places where lines cross, which it counts before it sweeps, so that a call past its share of crossings is refused at once and not after it has swept up to its share.
pub(in crate::draw) fn sweep_limits(work: u64) -> Limits {
    let work = work.min(MAX_SWEEP_WORK);
    let crossings = u128::from(MAX_CROSSINGS) * u128::from(work) / u128::from(MAX_SWEEP_WORK);
    Limits::default().with_sweep_work(work).with_crossings(u64::try_from(crossings).unwrap_or(MAX_CROSSINGS).max(1))
}

/// A fill as the library takes it: the odd-crossings rule.
fn filled(path: &BezPath, key: u64) -> Shape {
    Shape::new(PathData::from_bezpath(path), FillRule::EvenOdd, key)
}

/// The shape that is the union of the fills: one path with a contour for each boundary, holes included.
pub(super) fn union(fills: &[BezPath]) -> Result<BezPath, Problem> {
    let paths: Vec<PathData> = fills.iter().map(PathData::from_bezpath).collect();
    let inputs: Vec<(&PathData, FillRule)> = paths.iter().map(|p| (p, FillRule::EvenOdd)).collect();
    crate::tally::draw::sweep_called();
    try_unite_all_with(&inputs, PRECISION).map(|united| touch::apart(united.to_bezpath())).map_err(refusal)
}

/// The area every one of the fills covers.
pub(super) fn intersect(fills: &[BezPath]) -> Result<BezPath, Problem> {
    let shapes: Vec<Shape> = fills.iter().map(|f| filled(f, 0)).collect();
    crate::tally::draw::sweep_called();
    let made = try_pathfinder_checked(PathfinderOp::Intersect, &shapes, PRECISION).map_err(refusal)?;
    Ok(touch::apart(only_path(made)))
}

/// `first` less the union of `others`. Everything else of `first` is what is left, holes included.
pub(super) fn subtract(first: &BezPath, others: &[BezPath]) -> Result<BezPath, Problem> {
    // The keys name nothing here: the result has the back-most one, which is the first shape's.
    let mut shapes = vec![filled(first, 0)];
    shapes.extend(others.iter().map(|f| filled(f, 1)));
    crate::tally::draw::sweep_called();
    let made = try_pathfinder_checked(PathfinderOp::MinusFront, &shapes, PRECISION).map_err(refusal)?;
    Ok(touch::apart(only_path(made)))
}

/// The faces of the fills laid together, cut by the cutting lines: each is one path, outer boundary and holes, in the order SHAPEOPS-ORDER gives: by the top
/// of its box, highest first, then by its left side, leftmost first. Two faces that only touch are two, which the library may give as one ([`touch::parted`]).
pub(super) fn fragment(fills: &[BezPath], cuts: &[BezPath]) -> Result<Vec<BezPath>, Problem> {
    let mut shapes: Vec<Shape> = fills.iter().enumerate().map(|(i, f)| filled(f, i as u64)).collect();
    shapes.extend(cuts.iter().flat_map(open_pieces).map(|piece| filled(&piece, CUT)));
    crate::tally::draw::sweep_called();
    let made = try_pathfinder_checked(PathfinderOp::Divide, &shapes, PRECISION).map_err(refusal)?;
    let faces: Vec<BezPath> = made.into_iter().filter(|s| s.key != CUT && !s.path.is_empty()).map(|s| s.path.to_bezpath()).collect();
    Ok(in_order(touch::parted(faces)?))
}

/// Trim: the stretches of the paths of `runs` between the places where they cross, touch or meet themselves, in the order the library gives them: the paths in
/// the order of `runs`, and each path's stretches in path order **from its first cut** (a closed path starts at the first place it is cut after its own start, so the
/// stretch that holds its start comes last). A path nothing cuts is its own single stretch, and a stretch that two paths run along is kept once, in the place of the
/// earlier path.
///
/// This is the library's `try_split_at_crossings`, not its `Trim`, which is the illustration app's operation (it removes what a shape in front hides of one behind), nor
/// its Pathfinder Outline, which closes an open path as the filled operations do, so that the places an open path crosses are lost. It cuts each path where three or
/// more edges meet in the planar map of all of them, every edge whatever it fills (a crossing, the end of a path on another, a place a path meets itself), keeps each
/// piece's own segments (a line stays a line, a curve is cut exactly where it is crossed), keeps an open path open, and gives a path nothing crosses as itself. Its
/// refusals are the library's: too many segments, too many places where they cross, a number that is not finite; and no piece at all for paths that reach somewhere,
/// which is the library finding no map it can sweep (coordinates too large for it), refused as too degenerate.
///
/// **Every path goes in as one shape**, a subpath each. The library holds the windings of every shape it is given for each piece of the sweep that lies across it, which
/// is about 90 bytes for the square of the number of *shapes* when they lie across one another's heights: 20,000 separate segments, given as 20,000 shapes, took 24 GB and
/// were killed. One shape holding them costs what the paths do. Nothing here needs a shape's key, and which path a piece came from is told by where it is.
///
/// **A closed path goes in closed** ([`push_run`]): the library cuts an open path at its two ends, so a closed path given open would be cut at its start as well.
///
/// **The cut is made at [`SCALE`] times the size**, as Offset's work is, at the precision scaled with it, and the pieces are scaled back. The library's sweep puts a
/// crossing within its tolerance of where it is, a tolerance that is never under 1E-6 whatever the size, and cuts a path there only when the crossing lies within a ten
/// millionth of the drawing's size of it: in a drawing a few inches across a crossing could lie too far from both paths to cut either. At a thousand times the size it
/// lies a thousand times closer.
pub(super) fn trim_pieces(runs: &[Run]) -> Result<Vec<Run>, Problem> {
    let mut all = BezPath::new();
    for run in runs {
        push_run(&mut all, run, SCALE);
    }
    let rect = bounds([&all]).ok_or_else(|| Problem::failed("the shapes have no geometry to cut"))?;
    crate::tally::draw::sweep_called();
    let made = try_split_at_crossings(&[filled(&all, 0)], PRECISION * SCALE).map_err(refusal)?;
    if made.is_empty() && (rect.width() > 0.0 || rect.height() > 0.0) {
        return Err(refusal(PathOpsError::Degenerate));
    }
    Ok(made.iter().flat_map(|piece| runs_of(&piece.path.to_bezpath())).map(|piece| piece.scaled(1.0 / SCALE)).collect())
}

/// `run` at `k` times its size added to `all` as a subpath: a closed run (its ends within the tolerance at its own size) with its last point put on its start and a
/// close, so that the library takes it as a loop; an open run as it is.
fn push_run(all: &mut BezPath, run: &Run, k: f64) {
    let closed = run.closed();
    let run = run.scaled(k);
    let path = run.path();
    let last = path.elements().len().saturating_sub(1);
    for (i, el) in path.elements().iter().enumerate() {
        all.push(match *el {
            PathEl::LineTo(_) if closed && i == last => PathEl::LineTo(run.start),
            PathEl::CurveTo(a, b, _) if closed && i == last => PathEl::CurveTo(a, b, run.start),
            other => other,
        });
    }
    if closed {
        all.close_path();
    }
}

/// The one path a pathfinder result holds, or an empty path for none.
pub(crate) fn only_path(made: Vec<Shape>) -> BezPath {
    let mut all = BezPath::new();
    for shape in made {
        for sub in &shape.path.subpaths {
            sub.to_bezpath_into(&mut all);
        }
    }
    all
}

/// The faces by the top of their boxes, highest first, then by their left sides, leftmost first. The sides are compared to a hundred-millionth, as whole
/// numbers, so that the order is a total one (a comparison with a tolerance is not, and a sort given one may panic) and two edges a rounding apart tie.
#[expect(clippy::cast_possible_truncation, reason = "the coordinate is rounded and saturates at i64's range")]
fn in_order(mut faces: Vec<BezPath>) -> Vec<BezPath> {
    fn key(path: &BezPath) -> (std::cmp::Reverse<i64>, i64) {
        let rect = path.bounding_box();
        let q = |v: f64| if v.is_finite() { (v / 1.0e-8).round() as i64 } else { 0 };
        (std::cmp::Reverse(q(rect.y1)), q(rect.x0))
    }
    faces.sort_by_cached_key(key);
    faces
}

/// Whether a subpath that starts at `start` and ends at `end` is a ring.
fn is_ring(start: Point, end: Point) -> bool {
    start.distance(end) <= MERGE
}

/// The open pieces a path of cutting lines is made of: every subpath without its closing, and a subpath that comes back to its start in two, so that none
/// ends where it starts (the library takes such a ring for a closed shape and fills it, where a cutting line fills nothing).
pub(super) fn open_pieces(path: &BezPath) -> Vec<BezPath> {
    let mut pieces: Vec<BezPath> = Vec::new();
    let mut run: Vec<PathSeg> = Vec::new();
    let mut start: Option<Point> = None;
    let mut flush = |run: &mut Vec<PathSeg>, start: Option<Point>| {
        let segs = std::mem::take(run);
        if let Some(start) = start {
            split_run(segs, start, &mut pieces);
        }
    };
    let mut pen: Option<Point> = None;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                flush(&mut run, start);
                start = Some(p);
                pen = Some(p);
            }
            PathEl::ClosePath => {
                // The closing edge is part of the cutting line: a straight edge back to the start where the path does not end there.
                if let (Some(from), Some(to)) = (pen, start)
                    && from.distance(to) > 0.0
                {
                    run.push(PathSeg::Line(kurbo::Line::new(from, to)));
                }
                pen = start;
                flush(&mut run, start);
                start = None;
            }
            PathEl::LineTo(p) => push_seg(&mut run, &mut pen, |from| PathSeg::Line(kurbo::Line::new(from, p)), p),
            PathEl::QuadTo(c, p) => push_seg(&mut run, &mut pen, |from| PathSeg::Quad(kurbo::QuadBez::new(from, c, p)), p),
            PathEl::CurveTo(a, b, p) => push_seg(&mut run, &mut pen, |from| PathSeg::Cubic(kurbo::CubicBez::new(from, a, b, p)), p),
        }
    }
    flush(&mut run, start);
    pieces
}

fn push_seg(run: &mut Vec<PathSeg>, pen: &mut Option<Point>, make: impl FnOnce(Point) -> PathSeg, to: Point) {
    if let Some(from) = *pen {
        run.push(make(from));
        *pen = Some(to);
    }
}

/// The segments of one subpath as open paths: whole when it does not come back to its start, in two when it does.
fn split_run(mut segs: Vec<PathSeg>, start: Point, pieces: &mut Vec<BezPath>) {
    let Some(last) = segs.last().map(PathSeg::end) else { return };
    let mut open = |segs: &[PathSeg]| {
        let mut path = BezPath::new();
        if let Some(first) = segs.first() {
            path.move_to(first.start());
            for seg in segs {
                match seg {
                    PathSeg::Line(l) => path.line_to(l.p1),
                    PathSeg::Quad(q) => path.quad_to(q.p1, q.p2),
                    PathSeg::Cubic(c) => path.curve_to(c.p1, c.p2, c.p3),
                }
            }
            pieces.push(path);
        }
    };
    if !is_ring(start, last) {
        open(&segs);
        return;
    }
    if segs.len() == 1 {
        if let Some(only) = segs.pop() {
            let (a, b) = only.subdivide();
            open(&[a]);
            open(&[b]);
        }
        return;
    }
    let (head, tail) = segs.split_at(segs.len() / 2);
    open(head);
    open(tail);
}

/// The points of a path element that a curve is drawn through or pulled by: its end and its control points.
fn points_of(el: &PathEl) -> impl Iterator<Item = Point> + use<> {
    let (a, b, c) = match *el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => (Some(p), None, None),
        PathEl::QuadTo(control, p) => (Some(control), Some(p), None),
        PathEl::CurveTo(first, second, p) => (Some(first), Some(second), Some(p)),
        PathEl::ClosePath => (None, None, None),
    };
    [a, b, c].into_iter().flatten()
}

/// Whether a ring (the elements of one subpath) lies along one line: no point of it, control points included, is more than [`MERGE`] from the line through its first point
/// and the point farthest from it. A ring of one point, a line there and back and a run along one line do, and so cover no area. Worked in lengths scaled by the ring's
/// reach, so that a ring of 1E300 overflows to nothing: where the reach is not a number the ring is not flat, and the library refuses it in words.
fn ring_is_flat(ring: &[PathEl]) -> bool {
    let points = || ring.iter().flat_map(points_of);
    let Some(origin) = points().next() else { return true };
    let reach = points().fold(0.0_f64, |most, p| most.max((p.x - origin.x).abs()).max((p.y - origin.y).abs()));
    if !reach.is_finite() {
        return false;
    }
    if reach <= MERGE {
        return true;
    }
    let unit = |p: Point| Vec2::new((p.x - origin.x) / reach, (p.y - origin.y) / reach);
    let Some(far) = points().map(unit).max_by(|a, b| a.hypot2().total_cmp(&b.hypot2())) else { return true };
    let length = far.hypot();
    let thickest = points().map(unit).map(|v| (far.x * v.y - far.y * v.x).abs() / length).fold(0.0_f64, f64::max);
    thickest * reach <= MERGE
}

/// Whether the fill `path` may cover an area: some ring of it, a subpath, is thicker than [`MERGE`] in some direction. It is the cheap condition that has to hold for a fill
/// area (SHAPEOPS-NEEDS: a line, a point and a run along one line have none), and it is **not the area**: it runs no sweep, and its cost is the elements of the path, which
/// the reading has bounded, where `try_area` is a full sweep of the library and costs what its crossings do. A ring that crosses itself so that its area is nothing under
/// the odd-crossings rule (two equal squares one over the other) passes, and the operation's own result says there is nothing left of it, in words.
pub(in crate::draw) fn may_cover_area(path: &BezPath) -> bool {
    path.elements().chunk_by(|_, next| !matches!(next, PathEl::MoveTo(_))).any(|ring| !ring_is_flat(ring))
}

/// The box that holds every path, curves by their true extent: `None` for no path or a box that is not a number.
pub(super) fn bounds<'a>(paths: impl IntoIterator<Item = &'a BezPath>) -> Option<Rect> {
    let rect = paths.into_iter().filter(|p| !p.elements().is_empty()).map(|p| p.bounding_box()).reduce(|a, b| a.union(b))?;
    [rect.x0, rect.y0, rect.x1, rect.y1].iter().all(|v| v.is_finite()).then_some(rect)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/ops/tests.rs"]
mod tests;
