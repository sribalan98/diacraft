//! Where the pin of a shape is in its own frame, worked out with the size the markup has now.

use diacraft_doc::{Cell, Sheet};

use crate::ext::names::Gone;
use crate::ext::payload::Tier2;

/// What a pin's place is worth in the markup's frame: the formula `Width*k` (or `Height*k`, or the plain size) worked out with the markup's size, since the value the
/// style cached was worked out with the size the shape had when it was written; any other formula, or a constant, is the value it holds, and **0 for a value that is no
/// number**, as the shape is drawn (`own::frame_number`). The writer predicts the reader with this very function.
pub(crate) fn place_value(cell: &Cell, size: Option<f64>, size_name: &str) -> Option<f64> {
    if let (Some(text), Some(size)) = (cell.formula.text(), size) {
        let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        if text == size_name {
            return Some(size);
        }
        if let Some(k) = text.strip_prefix(size_name).and_then(|r| r.strip_prefix('*')).and_then(|k| k.parse::<f64>().ok()).filter(|k| k.is_finite())
        {
            return Some(k * size);
        }
    }
    Some(cell.value.as_ref()?.number().unwrap_or(0.0)).filter(|n| n.is_finite())
}

/// [`place_value`] of the pin's place `place` that `t` carries along the side `size_name`, `size` long in the markup, **as the markup's frame has it**: `None` when it carries none. A side the model has
/// below 0 is drawn at its length with the same middle, so a place in it is the whole length further on. **A middle carried beside a size that is still the markup's is the number it holds**
/// ([`old_middle`]): the writer carries both for a number that is not the middle.
///
/// **A place that is said to be gone is 0**, which is what the shape is drawn by when neither it nor its master states one.
pub(super) fn carried_place(t: &Tier2, place: &str, size: Option<f64>, size_name: &str) -> Option<f64> {
    let side = t.cells.get(size_name);
    let held = side.and_then(number);
    let backward = held.is_some_and(|v| v < 0.0);
    let Some(cell) = t.cells.get(place) else {
        return is_gone(t, place).then(|| size.filter(|_| backward).unwrap_or(0.0));
    };
    let as_markup = side.is_some() && held.zip(size).is_none_or(|(held, size)| (held.abs() - size).abs() <= super::FRAME_TOLERANCE);
    let kept = if as_markup && is_middle(cell, size_name) { number(cell) } else { None };
    match size.filter(|_| backward) {
        Some(length) => kept.or_else(|| place_value(cell, Some(-length), size_name)).map(|at| at + length),
        None => kept.or_else(|| place_value(cell, size, size_name)),
    }
}

/// The number the pin's place `place` holds beside the formula of the middle of the side `size_name`, `extent` long in the markup, when it is **not** the middle: a drawing may hold the value
/// that the size gave before it last changed, or a size that is no number, and the shape is drawn by the numbers. `None` for a place that is the middle, or has another formula or none.
pub(crate) fn old_middle(sheet: &Sheet, place: &str, size_name: &str, extent: f64) -> Option<f64> {
    let cell = sheet.cells.get(place).filter(|cell| is_middle(cell, size_name))?;
    let side = sheet.cells.get(size_name).and_then(number).unwrap_or(extent);
    number(cell).filter(|held| (held - side / 2.0).abs() > super::FRAME_TOLERANCE)
}

/// Whether `t` says that the model has no cell `name`.
pub(super) fn is_gone(t: &Tier2, name: &str) -> bool {
    t.gone.iter().any(|gone| matches!(gone, Gone::Cell(cell) if cell == name))
}

/// Whether `t` says that the model has no place of the pin along one of its sides.
pub(crate) fn lacks_a_place(t: &Tier2) -> bool {
    is_gone(t, "LocPinX") || is_gone(t, "LocPinY")
}

/// Whether the cell's formula is the middle of the side `size_name`, as the reader writes it.
fn is_middle(cell: &Cell, size_name: &str) -> bool {
    cell.formula.text().and_then(|text| text.strip_prefix(size_name)) == Some("*0.5")
}

fn number(cell: &Cell) -> Option<f64> {
    cell.value.as_ref()?.number().filter(|n| n.is_finite())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/pin_place/tests.rs"]
mod tests;
