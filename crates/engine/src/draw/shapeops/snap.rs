//! Trim's touching: the end of an open path within [`MERGE`], the closure tolerance, of another path touches it.
//!
//! The library cuts only where paths meet exactly, so each end of an open path within [`MERGE`] of a segment of another path, or of its own farther
//! along, is moved first onto the nearest point of that segment, or onto a vertex near it. An end near the end of another open path stays (Join
//! chains those), and middles that pass close without crossing are [`super::touch`]'s. The segments go in a grid of at most 128 cells across, or a list
//! past [`MAX_CELLS`]; every registration, try and nearest-point search is charged a step, and the command is refused past [`STEPS`].

use std::collections::HashMap;

use kurbo::{CubicBez, Line, ParamCurve, ParamCurveExtrema, ParamCurveNearest, PathSeg, Point, Rect};

use super::MERGE;
use super::runs::{Run, Seg};
use crate::draw::Problem;

/// The most steps the snapping takes: each is a few nanoseconds.
pub(super) const STEPS: u64 = 20_000_000;

/// The most cells one segment is put in; one that covers more is looked through for every end.
const MAX_CELLS: i64 = 256;

/// How many cells the grid has across the drawing.
const ACROSS: f64 = 128.0;

/// The steps the nearest-point search of one segment is charged.
const NEAREST: u64 = 16;

/// One segment of a run, with its box grown by [`MERGE`].
struct Item {
    run: usize,
    k: usize,
    seg: PathSeg,
    from: Point,
    to: Point,
    rect: Rect,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Start,
    Finish,
}

/// The grid: the origin and size of a cell, the boxes by cell, and the boxes too big for it. A box is known by its place in the list the grid was built from.
pub(super) struct Grid {
    origin: Point,
    size: f64,
    cells: HashMap<(i64, i64), Vec<usize>>,
    big: Vec<usize>,
}

impl Grid {
    #[expect(clippy::cast_possible_truncation, reason = "the cell is floored and clamped from 0 to 4 * ACROSS (512)")]
    fn cell(&self, p: Point) -> (i64, i64) {
        let at = |v: f64, o: f64| ((v - o) / self.size).floor().clamp(0.0, 4.0 * ACROSS) as i64;
        (at(p.x, self.origin.x), at(p.y, self.origin.y))
    }

    pub(super) fn build(rects: &[Rect], steps: &mut u64) -> Result<Grid, Problem> {
        let everything = rects.iter().copied().reduce(|a, b| a.union(b)).unwrap_or(Rect::ZERO);
        let size = (everything.width().max(everything.height()) / ACROSS).max(8.0 * MERGE);
        let mut grid = Grid { origin: Point::new(everything.x0, everything.y0), size, cells: HashMap::new(), big: Vec::new() };
        for (n, rect) in rects.iter().enumerate() {
            let ((x0, y0), (x1, y1)) = (grid.cell(Point::new(rect.x0, rect.y0)), grid.cell(Point::new(rect.x1, rect.y1)));
            charge(steps, 1)?;
            if (x1 - x0 + 1).saturating_mul(y1 - y0 + 1) > MAX_CELLS {
                grid.big.push(n);
                continue;
            }
            for x in x0..=x1 {
                for y in y0..=y1 {
                    charge(steps, 1)?;
                    grid.cells.entry((x, y)).or_default().push(n);
                }
            }
        }
        Ok(grid)
    }

    /// The boxes that may hold `p`: the ones too big for the grid and the ones registered in its cell.
    pub(super) fn at(&self, p: Point) -> impl Iterator<Item = usize> + '_ {
        self.big.iter().chain(self.cells.get(&self.cell(p)).into_iter().flatten()).copied()
    }

    /// The boxes that meet the box `m`, each once and `m` with them, handed to `look`: the ones in the cells it covers, or all of them for one too big for the grid.
    pub(super) fn meeting(
        &self,
        rects: &[Rect],
        m: usize,
        steps: &mut u64,
        mut look: impl FnMut(usize, &mut u64) -> Result<(), Problem>,
    ) -> Result<(), Problem> {
        let Some(own) = rects.get(m) else { return Ok(()) };
        let meets = |n: usize| rects.get(n).filter(|other| own.overlaps(**other));
        if self.big.binary_search(&m).is_ok() {
            for n in 0..rects.len() {
                charge(steps, 1)?;
                if meets(n).is_some() {
                    look(n, steps)?;
                }
            }
            return Ok(());
        }
        for &n in &self.big {
            charge(steps, 1)?;
            if meets(n).is_some() {
                look(n, steps)?;
            }
        }
        let ((x0, y0), (x1, y1)) = (self.cell(Point::new(own.x0, own.y0)), self.cell(Point::new(own.x1, own.y1)));
        for at in (x0..=x1).flat_map(|x| (y0..=y1).map(move |y| (x, y))) {
            for &n in self.cells.get(&at).into_iter().flatten() {
                charge(steps, 1)?;
                // Two boxes can share many cells: the one with the lower corner of what they share has the pair.
                if meets(n).is_some_and(|other| self.cell(Point::new(own.x0.max(other.x0), own.y0.max(other.y0))) == at) {
                    look(n, steps)?;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn charge(steps: &mut u64, n: u64) -> Result<(), Problem> {
    *steps = steps.checked_sub(n).ok_or_else(|| {
        Problem::failed(format!(
            "Trim would take more than {STEPS} steps to find which paths touch: too many paths end close to others, and the command is refused"
        ))
    })?;
    Ok(())
}

fn items_of(runs: &[Run]) -> Vec<Item> {
    let mut items = Vec::new();
    for (run, r) in runs.iter().enumerate() {
        let mut pen = r.start;
        for (k, seg) in r.segs.iter().enumerate() {
            let path_seg = match *seg {
                Seg::Line(p) => PathSeg::Line(Line::new(pen, p)),
                Seg::Cubic(a, b, p) => PathSeg::Cubic(CubicBez::new(pen, a, b, p)),
                // A run read from a shape holds no arc (only Fit Curve makes one, `runs.rs`), so no command reaches this arm: the chord is all one segment can say.
                Seg::Arc { to, .. } => PathSeg::Line(Line::new(pen, to)),
            };
            let rect = path_seg.bounding_box().inflate(MERGE, MERGE);
            items.push(Item { run, k, seg: path_seg, from: pen, to: seg.end(), rect });
            pen = seg.end();
        }
    }
    items
}

/// Where the end `at` of the run `run` (at `own` of its segments) should go, if it touches a segment: the nearest point of the nearest segment within [`MERGE`], or the
/// vertex it is near.
fn target(runs: &[Run], items: &[Item], grid: &Grid, run: usize, own: usize, at: Point, steps: &mut u64) -> Result<Option<Point>, Problem> {
    let mut best: Option<(f64, Point)> = None;
    let mut look = |n: usize, steps: &mut u64| -> Result<(), Problem> {
        charge(steps, 1)?;
        let Some(item) = items.get(n) else { return Ok(()) };
        let inside = item.rect.x0 <= at.x && at.x <= item.rect.x1 && item.rect.y0 <= at.y && at.y <= item.rect.y1;
        // The segment the end belongs to and the one next to it are the path the end is on: it touches no other part of itself within a joint.
        if (item.run == run && item.k.abs_diff(own) <= 1) || !inside {
            return Ok(());
        }
        charge(steps, NEAREST)?;
        let nearest = item.seg.nearest(at, 1.0e-9);
        let distance = nearest.distance_sq.sqrt();
        if distance.is_nan() || distance > MERGE {
            return Ok(());
        }
        let on = item.seg.eval(nearest.t);
        // The ends of open paths are the places two paths meet end to end, which cuts nothing. A vertex of anything else is where the end goes.
        let other = runs.get(item.run);
        let open = other.is_some_and(|r| !r.closed());
        let last = other.is_some_and(|r| item.k + 1 == r.segs.len());
        let (start_is_end, finish_is_end) = (open && item.k == 0, open && last);
        let vertex = [(item.from, start_is_end), (item.to, finish_is_end)].into_iter().find(|(p, _)| p.distance(on) <= MERGE);
        let place = match vertex {
            Some((_, true)) => return Ok(()),
            Some((p, false)) => p,
            None => on,
        };
        if distance > 0.0 && best.is_none_or(|(d, _)| distance < d) {
            best = Some((distance, place));
        }
        Ok(())
    };
    for n in grid.at(at) {
        look(n, steps)?;
    }
    Ok(best.map(|(_, p)| p))
}

/// Moves each end of an open run that touches another path (within [`MERGE`]) onto it. How many ends moved.
pub(super) fn snap_ends(runs: &mut [Run], steps: &mut u64) -> Result<usize, Problem> {
    let ends: Vec<(usize, End, Point)> =
        runs.iter().enumerate().filter(|(_, r)| !r.closed()).flat_map(|(i, r)| [(i, End::Start, r.start), (i, End::Finish, r.end())]).collect();
    if ends.is_empty() {
        return Ok(0);
    }
    let items = items_of(runs);
    let rects: Vec<Rect> = items.iter().map(|item| item.rect).collect();
    let grid = Grid::build(&rects, steps)?;
    let mut moves: Vec<(usize, End, Point)> = Vec::new();
    for (run, end, at) in ends {
        let own = match end {
            End::Start => 0,
            End::Finish => runs.get(run).map_or(0, |r| r.segs.len().saturating_sub(1)),
        };
        if let Some(to) = target(runs, &items, &grid, run, own, at, steps)? {
            moves.push((run, end, to));
        }
    }
    // The moves are made together, after every end has looked at the paths as they were drawn: an end that moved is not a place another end snaps to.
    let count = moves.len();
    for (run, end, to) in moves {
        let Some(r) = runs.get_mut(run) else { continue };
        match end {
            End::Start => r.start = to,
            End::Finish => match r.segs.last_mut() {
                Some(Seg::Line(p) | Seg::Cubic(_, _, p) | Seg::Arc { to: p, .. }) => *p = to,
                None => {}
            },
        }
    }
    Ok(count)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/snap/tests.rs"]
mod tests;
