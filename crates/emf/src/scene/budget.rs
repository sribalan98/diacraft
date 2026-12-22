//! The booleans a picture has spent, and the layers and runs of text its see-through fills have looked at.

use craft_geom::{FillRule, PathData};
use craft_pathops::{BoolOp, Limits, MAX_CROSSINGS, MAX_SWEEP_WORK, try_boolean, with_limits};
use kurbo::BezPath;

use crate::limits::{MAX_CUT_ELEMENTS, MAX_CUT_WORK, MAX_CUTS, MAX_SCENE_VISITS};
use crate::scene::NotCut;

/// How closely the path library refits the pieces it makes, in twips: a hundred-and-fiftieth of a pixel.
pub(crate) const PRECISION: f64 = 0.1;

/// The sweep one boolean may take, in the sweep line's units of work (about 17 million a second: 4 ms), and the places where segments cross that
/// it pays for: the same share of the library's limit on crossings as of its limit on work.
const SWEEP_WORK: u64 = 1 << 16;
const CROSSINGS: u64 = MAX_CROSSINGS * SWEEP_WORK / MAX_SWEEP_WORK;

/// The booleans a picture has spent, and the layers and runs of text its see-through fills have looked at.
#[derive(Default)]
pub(super) struct Budget {
    pub(super) cuts: u32,
    pub(super) work: u64,
    pub(super) visits: u64,
}

impl Budget {
    /// Whether a see-through fill may still look at a layer or a run of text, and the look counted.
    pub(super) fn visit(&mut self) -> bool {
        self.visits = self.visits.saturating_add(1);
        self.visits <= MAX_SCENE_VISITS
    }

    /// Whether anything is left to cut with: booleans, their work, and looks.
    pub(super) fn spent(&self) -> bool {
        self.cuts >= MAX_CUTS || self.work >= MAX_CUT_WORK || self.visits >= MAX_SCENE_VISITS
    }

    /// `a` (by `ar`) `op` `b` (by `br`), within the caps: a path whose contours fill the same by either rule.
    pub(super) fn op(&mut self, a: &BezPath, ar: FillRule, b: &BezPath, br: FillRule, op: BoolOp) -> Result<BezPath, NotCut> {
        let n = a.elements().len().saturating_add(b.elements().len());
        if self.cuts >= MAX_CUTS || n > MAX_CUT_ELEMENTS || self.work.saturating_add(n as u64) > MAX_CUT_WORK {
            return Err(NotCut);
        }
        self.cuts += 1;
        self.work = self.work.saturating_add(n as u64);
        let (a, b) = (PathData::from_bezpath(a), PathData::from_bezpath(b));
        with_limits(path_limits(), || try_boolean(&a, ar, &b, br, op, PRECISION)).map(|made| made.to_bezpath()).map_err(|_| NotCut)
    }
}

/// The path library's limits for one boolean of the writer: the elements of [`MAX_CUT_ELEMENTS`] and their outlines, and about 4 ms of sweep
/// (the caps of the see-through cut, and the unions).
pub(crate) fn path_limits() -> Limits {
    Limits::default().with_elements(MAX_CUT_ELEMENTS.saturating_mul(4)).with_sweep_work(SWEEP_WORK).with_crossings(CROSSINGS)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/scene/budget/tests.rs"]
mod tests;
