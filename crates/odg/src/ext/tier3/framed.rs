//! **The frame a one-dimensional shape written as a picture carries**, judged by the box of the picture.

use diacraft_doc::{CellName, Sheet};

use super::FRAME_TOLERANCE;
use crate::ext::payload::Tier2;
use crate::read::Affine;
use crate::write::elements::own::{POSE_CELLS, pose_2d};

/// Whether the frame the carried cells of `t` give is not where the markup (`native`) has the picture, or not of its size: another program moved or resized it, and the ends the data
/// holds are of the place it had. A frame that gives no place is one to leave out as well.
pub(super) fn is_moved(t: &Tier2, native: &Sheet) -> bool {
    let mut carried = Sheet::default();
    for name in POSE_CELLS {
        if let Some(cell) = t.cells.get(name).or_else(|| native.cells.get(name)) {
            carried.cells.insert(CellName::new(name), cell.clone());
        }
    }
    let (Some(was), Some(now)) = (pose_2d(&carried, &Affine::IDENTITY), pose_2d(native, &Affine::IDENTITY)) else { return true };
    // Not "far", so that a place that is no finite number is a move.
    let near = |a: f64, b: f64| (a - b).abs() <= FRAME_TOLERANCE;
    let same = near(was.centre.0, now.centre.0) && near(was.centre.1, now.centre.1);
    !(same && near(was.size.0.abs(), now.size.0.abs()) && near(was.size.1.abs(), now.size.1.abs()))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/framed/tests.rs"]
mod tests;
