//! The size locks of a two-dimensional shape: `LockWidth`, `LockHeight`, `LockAspect`.

use diacraft_doc::SheetRef;

use super::{Lock, is_on};
use crate::draw::Problem;
use crate::draw::read::Reader;

/// Lengths closer than this, relative to the larger, are one length: a size the window sends back unchanged has gone through inches and back.
const SAME_LENGTH: f64 = 1.0e-9;

/// The size locks of a two-dimensional shape: `LockWidth`, `LockHeight`, `LockAspect`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeLocks {
    pub width: bool,
    pub height: bool,
    pub aspect: bool,
}

/// What the size locks make of a size asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sizes {
    /// The size the shape takes (the one asked for, or with a kept axis or the proportions kept), and whether a lock changed it from the one asked for.
    To { width: f64, height: f64, held: bool },
    /// The locks keep the size whole (both size locks, or either with `LockAspect`) and the size asked for differs.
    Refused,
    /// A lock kept the one axis the size asked to change: nothing is left to change.
    Kept,
}

impl SizeLocks {
    /// The locks of the shape `sheet`.
    pub(crate) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> SizeLocks {
        SizeLocks { width: is_on(reader, sheet, Lock::Width), height: is_on(reader, sheet, Lock::Height), aspect: is_on(reader, sheet, Lock::Aspect) }
    }

    /// Whether any is on.
    pub fn any(self) -> bool {
        self.width || self.height || self.aspect
    }

    /// Whether the sizing handle that moves the width (`x`), the height (`y`) or both (a corner) has nothing it can change, so that the window gives it no press:
    /// each axis it moves is locked, or the locks keep the size whole (both size locks, or either with `LockAspect`).
    pub fn bars_handle(self, x: bool, y: bool) -> bool {
        let whole = (self.width && self.height) || (self.aspect && (self.width || self.height));
        whole || !((x && !self.width) || (y && !self.height))
    }

    /// The size a shape `old` (width, height) is given for the size asked `want`, `None` on an axis not asked for:
    /// a locked axis keeps its length and the other takes the one asked for (2 by 1 dragged to 3 by 4 comes to 2 by 4; to 3 by 1); with
    /// `LockAspect` alone both axes go by one factor, the one of the axis that changes when only one does (2 by 1 dragged by a side to 3 wide comes to 3 by 1.5),
    /// else the geometric mean of the two, as stretches a set; with both size locks, or either with `LockAspect`, a size that differs is refused.
    pub fn size(self, old: (f64, f64), want: (Option<f64>, Option<f64>)) -> Sizes {
        let asked = (want.0.unwrap_or(old.0), want.1.unwrap_or(old.1));
        let changes = (!same_length(asked.0, old.0), !same_length(asked.1, old.1));
        let whole = (self.width && self.height) || (self.aspect && (self.width || self.height));
        if whole {
            return if changes.0 || changes.1 { Sizes::Refused } else { Sizes::To { width: old.0, height: old.1, held: false } };
        }
        if self.aspect {
            let factor = |new: f64, was: f64| if was.abs() > 0.0 { new / was } else { 1.0 };
            let f = match changes {
                (false, false) => return Sizes::To { width: old.0, height: old.1, held: false },
                (true, false) => factor(asked.0, old.0),
                (false, true) => factor(asked.1, old.1),
                (true, true) => (factor(asked.0, old.0) * factor(asked.1, old.1)).abs().sqrt(),
            };
            let (width, height) = (old.0 * f, old.1 * f);
            let held = !(same_length(width, asked.0) && same_length(height, asked.1));
            // Twice as wide and half as high is one factor of 1: the proportions leave nothing to change.
            if held && same_length(width, old.0) && same_length(height, old.1) {
                return Sizes::Kept;
            }
            return Sizes::To { width, height, held };
        }
        let width = if self.width { old.0 } else { asked.0 };
        let height = if self.height { old.1 } else { asked.1 };
        let held = (self.width && changes.0) || (self.height && changes.1);
        if held && same_length(width, old.0) && same_length(height, old.1) {
            return Sizes::Kept;
        }
        Sizes::To { width, height, held }
    }

    /// The box a person's resize of one shape leaves, in the shape's own frame, where the old box is (0, 0) to `old` and `asked` is the box the drag asks for (lower left, upper right):
    /// the rule `shape.resize` with `id` writes, for a window that shows the drag as the release leaves it. **A kept axis keeps the box's place and
    /// length along it** (the cell is not written and the pin is held), the other is as asked; **`LockAspect` alone** sizes both axes by one factor, the side or corner pulled
    /// moving and an axis the box does not change growing about its middle (`proportional_low`); a size the locks keep whole, or leave nothing to change, is the old box.
    pub fn frame_of(self, old: (f64, f64), asked: ((f64, f64), (f64, f64))) -> ((f64, f64), (f64, f64)) {
        let want = (asked.1.0 - asked.0.0, asked.1.1 - asked.0.1);
        match self.size(old, (Some(want.0), Some(want.1))) {
            Sizes::Refused | Sizes::Kept => ((0.0, 0.0), old),
            Sizes::To { width, height, .. } if self.aspect && !(self.width || self.height) => {
                let lo = (proportional_low(asked.0.0, want.0, old.0, width), proportional_low(asked.0.1, want.1, old.1, height));
                (lo, (lo.0 + width, lo.1 + height))
            }
            Sizes::To { width, height, .. } => {
                let axis = |kept: bool, lo: f64, len: f64, was: f64| if kept { (0.0, was) } else { (lo, lo + len) };
                let (x, y) = (axis(self.width, asked.0.0, width, old.0), axis(self.height, asked.0.1, height, old.1));
                ((x.0, y.0), (x.1, y.1))
            }
        }
    }

    /// The lock the words name for a shape whose size it held: `LockAspect` when it is on, else the size lock of the axis held.
    pub fn named(self) -> Lock {
        match (self.aspect, self.width, self.height) {
            (true, ..) => Lock::Aspect,
            (false, true, false) => Lock::Width,
            (false, false, true) => Lock::Height,
            _ => Lock::Width,
        }
    }

    /// The words of a size the locks keep whole: "locked against sizing (`LockWidth` and `LockHeight`)" and the like.
    pub fn whole_words(self) -> &'static str {
        match (self.width, self.height, self.aspect) {
            (true, true, _) => "LockWidth and LockHeight",
            (true, false, _) => "LockWidth and LockAspect",
            _ => "LockHeight and LockAspect",
        }
    }
}

fn same_length(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME_LENGTH * a.abs().max(b.abs()).max(1.0)
}

/// The words for one shape whose size the locks kept whole.
pub(crate) fn size_refusal(name: &str, locks: SizeLocks) -> Problem {
    Problem::failed(format!(
        "{name} is locked against sizing ({}), so it was not sized; a lock is cleared in the Protection dialog or the ShapeSheet",
        locks.whole_words()
    ))
}

/// Where the low edge of a box that `LockAspect` makes `new` long goes along one of the shape's own axes: the box asked for has its low edge at `lo`,
/// is `len` long, and the shape was `was` long (its old box is 0 to `was`). An edge of the old box the asked box keeps stays, so the side or the corner pulled is the one that
/// moves; an axis the box does not change grows about its middle; one whose two edges both move grows about the middle asked for.
pub(crate) fn proportional_low(lo: f64, len: f64, was: f64, new: f64) -> f64 {
    let close = |a: f64, b: f64| (a - b).abs() <= 1.0e-9 * a.abs().max(b.abs()).max(1.0);
    let hi = lo + len;
    match (close(lo, 0.0), close(hi, was)) {
        (true, false) => lo,
        (false, true) => hi - new,
        (true, true) => (was - new) / 2.0,
        (false, false) => (lo + hi - new) / 2.0,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/protect/size_locks/tests.rs"]
mod tests;
