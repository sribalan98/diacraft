//! Glue of a one-dimensional shape's end to another one-dimensional shape's line:
//! a cause of a cause-and-effect diagram keeps its arrowhead on the
//! line it feeds. A line takes such glue when its `User.GlueToLine` row is true; any other line is refused.
//!
//! * The end is glued at the point of the line nearest where it is, as a share `t` of the line from its begin, held between 0 and 1.
//! * Its two cells hold `Sheet.N!BeginX+(Sheet.N!EndX-Sheet.N!BeginX)*t` and the same in y, so a recalculation carries the end with the line; the
//!   three formats keep the formulas.
//! * No `Connect` row is written, for no part number names a point of a line's geometry: the end answers as free.
//! * Both shapes stand on the page itself; a shape in a group is refused in words. One undo step with the command.

use diacraft_doc::{CellAddr, CellEdit, Document, RowKey, SheetRef, Value};

use crate::draw::Problem;
use crate::draw::connectors::Which;
use crate::draw::read::Reader;
use crate::stencil::number_text;

/// The `User` row of a line that takes the glue of another line's end.
pub(crate) const MARK: &str = "GlueToLine";

/// Whether shape `id` of `page` is a line that takes an end's glue: a one-dimensional shape whose `User.GlueToLine` is true.
pub(crate) fn takes_glue(doc: &Document, page: u32, id: u32) -> bool {
    let reader = Reader::new(doc);
    let Some(at) = reader.find(page, id) else { return false };
    let sheet = SheetRef::Shape(at);
    reader.is_one_d(&sheet) && user_flag(doc, &sheet)
}

/// `User.GlueToLine` as the shape resolves it, through its master.
fn user_flag(doc: &Document, sheet: &SheetRef) -> bool {
    let address = CellAddr::in_row("User", None, RowKey::Name(MARK.into()), "Value");
    diacraft_doc::Resolver::new(doc)
        .resolve(sheet, &address)
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().trim().to_ascii_uppercase()))
        .is_some_and(|text| text == "TRUE" || text == "1")
}

/// The formula of the cell of the `axis` (`X` or `Y`) of an end held on the line `target` at the share `share` of the way from the line's begin to its end.
fn held_formula(target: u32, axis: &str, share: &str) -> String {
    format!("Sheet.{target}!Begin{axis}+(Sheet.{target}!End{axis}-Sheet.{target}!Begin{axis})*{share}")
}

/// The line an end is held on, by its `ID`, when the formulas of its two cells, `x` and `y`, are **exactly** what [`glue`] writes: one line and one share, a number from 0 to 1.
pub(crate) fn held_on(x: &str, y: &str) -> Option<u32> {
    let target: u32 = x.strip_prefix("Sheet.")?.split_once('!')?.0.parse().ok()?;
    let share = x.rsplit_once(")*")?.1;
    let t: f64 = share.parse().ok()?;
    ((0.0..=1.0).contains(&t) && x == held_formula(target, "X", share) && y == held_formula(target, "Y", share)).then_some(target)
}

/// Glues end `which` of the 1-D shape `id` to the line `target`. The caller settles the page.
pub(crate) fn glue(doc: &mut Document, page: u32, id: u32, which: Which, target: u32) -> Result<(), Problem> {
    if id == target {
        return Err(Problem::bad("a line's end is not glued to its own line"));
    }
    if crate::draw::connector_glue::hangs_on(doc, page, target, id) {
        return Err(Problem::bad(format!(
            "shape {target} hangs on shape {id} (an end of it is held on it, directly or through other lines and connectors): gluing shape {id}'s end to it would make a loop"
        )));
    }
    let (end, line_begin, line_end) = {
        let reader = Reader::new(doc);
        let at = reader.find(page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
        let to = reader.find(page, target).ok_or_else(|| Problem::bad(format!("page {page} has no shape {target}")))?;
        if let Some(layer) = crate::draw::layers::glue_barred(reader.worked(), page, &to) {
            return Err(Problem::bad(crate::draw::layers::glue_words(target, &layer)));
        }
        if at.path.len() > 1 || to.path.len() > 1 {
            return Err(Problem::bad("a line in a group takes no glue of another line's end yet; ungroup it first"));
        }
        let (sheet, line) = (SheetRef::Shape(at), SheetRef::Shape(to));
        let point = |s: &SheetRef, x: &str, y: &str| (reader.number(s, x), reader.number(s, y));
        (point(&sheet, which.x_cell(), which.y_cell()), point(&line, "BeginX", "BeginY"), point(&line, "EndX", "EndY"))
    };
    let along = (line_end.0 - line_begin.0, line_end.1 - line_begin.1);
    let squared = along.0 * along.0 + along.1 * along.1;
    if !(squared.is_finite() && squared > 0.0) {
        return Err(Problem::failed(format!("shape {target} is a line of no length")));
    }
    let t = (((end.0 - line_begin.0) * along.0 + (end.1 - line_begin.1) * along.1) / squared).clamp(0.0, 1.0);
    let place = (line_begin.0 + along.0 * t, line_begin.1 + along.1 * t);
    let share = format!("{t}");
    let cell = |axis: &str, value: f64| {
        diacraft_doc::Cell::with_formula(&held_formula(target, axis, &share), Some(Value::from_text(&number_text(value)))).with_unit("IN")
    };
    let at = crate::draw::require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at);
    let writes = vec![
        (sheet.clone(), CellAddr::direct(which.x_cell()), CellEdit::Cell(cell("X", place.0))),
        (sheet, CellAddr::direct(which.y_cell()), CellEdit::Cell(cell("Y", place.1))),
    ];
    crate::draw::write_cells(doc, writes)?;
    // The end was perhaps glued to a shape before: that glue is let go of, as a new place for an end lets it go.
    crate::draw::connectors::set_glue(doc, page, id, which, None)?;
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/line_glue/tests.rs"]
mod tests;
