//! **The number a cell of a shape holds**, for the arithmetic of its frame.

use diacraft_doc::{Sheet, Value};

use super::POSE_CELLS;

/// The number a cell holds, or 0 when the sheet has no such cell (a frame's `Angle` and flips are only there when they are not 0); `None` for a
/// cell whose value is not a number.
pub(crate) fn cell_number(sheet: &Sheet, name: &str) -> Option<f64> {
    match sheet.cell(name) {
        None => Some(0.0),
        Some(cell) => cell.value.as_ref().and_then(Value::number),
    }
}

/// The number a cell of a frame (a place, a size, a turn, a flip, an end) counts for: [`cell_number`], and **0 for a value that is no number** (`Themed`), as a shape that holds one is
/// drawn. The markup is written for that 0, and the cell itself is DiaCraft's data. `None` for a cell with no value.
pub(crate) fn frame_number(sheet: &Sheet, name: &str) -> Option<f64> {
    cell_number(sheet, name).or_else(|| sheet.cell(name)?.value.as_ref().map(|_| 0.0))
}

/// Whether a cell of the frame that held a number in `base`, the shape as it was read, holds a value that is none in `now`: an edit the markup has no word for.
pub(crate) fn frame_lost_a_number(base: &Sheet, now: &Sheet) -> bool {
    POSE_CELLS.iter().any(|name| cell_number(now, name).is_none() && cell_number(base, name).is_some())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/own/cell_number/tests.rs"]
mod tests;
