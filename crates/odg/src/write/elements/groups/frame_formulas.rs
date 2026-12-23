//! **The frame and pose cells of a group that ride in its entry of DiaCraft's document file** (item 5).

use diacraft_doc::{Cell, FormulaSlot, Sheet, Value};

use super::super::own;
use super::tolerance;

/// Whether a cell holds more than a number: a formula of its own, or a value that is no number.
pub(crate) fn is_more_than_a_number(cell: &Cell) -> bool {
    matches!(cell.formula, FormulaSlot::Local(_)) || cell.value.as_ref().is_some_and(|value| value.number().is_none())
}

/// Whether the frame or pose cell `name` of a group holds a formula that the markup cannot say and that the reader does not make: such a cell rides, formula and value, in the group's
/// entry. **The local pin at the middle**, `Width*0.5` and `Height*0.5`, is what the reader makes for a group, and rides in no entry (but see [`rides_in_entry`]); a plain number rides in none
/// either. **A value that is no number** (`Themed` in an `Angle`) rides as a formula does: the group is drawn by the 0 it counts for ([`own::frame_number`]), and the markup has no word for it.
pub(crate) fn rides_as_frame_formula(name: &str, cell: &Cell) -> bool {
    let number = cell.value.as_ref().is_none_or(|value| value.number().is_some());
    is_more_than_a_number(cell) && !(number && middle_of(name, cell).is_some())
}

/// Whether the cell `name` of the group whose own sheet is `sheet` rides in its entry: [`rides_as_frame_formula`], and a local pin whose number is not the middle its formula says. A drawing may
/// hold the number that the size gave before it last changed, or a size that is no number; the group is drawn by the number, and the reader gives a pin that is not at the middle no formula.
pub(crate) fn rides_in_entry(sheet: &Sheet, name: &str, cell: &Cell) -> bool {
    let old_middle = || {
        let side = middle_of(name, cell).filter(|side| sheet.cell(side).is_some()).and_then(|side| own::frame_number(sheet, side));
        let held = cell.value.as_ref().and_then(Value::number);
        held.zip(side).is_some_and(|(held, side)| (held - side * 0.5).abs() > tolerance(side.abs()))
    };
    rides_as_frame_formula(name, cell) || old_middle()
}

/// The side of the frame that the local pin `name` says the middle of.
fn middle_of(name: &str, cell: &Cell) -> Option<&'static str> {
    match (name, cell.formula.text()?) {
        ("LocPinX", "Width*0.5") => Some("Width"),
        ("LocPinY", "Height*0.5") => Some("Height"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/groups/frame_formulas/tests.rs"]
mod tests;
