//! What a nested instance holds of its group: its `Width` and `PinX` are `Sheet.<group>!Width*<factor>` and its `Height` and `PinY`
//! `Sheet.<group>!Height*<factor>`, so the members follow the group when it is resized. The rule and the sample counts are in
//! `docs/commands/shapes.md`, "Members made from a master" (the form is).
//!
//! The factor is the member's number over the group's, so the cell keeps the number it held, its cached value and its unit (`IN` when it had none).
//! Where no form is given the value is kept, as the docs list: a one-dimensional instance among them, whose size and pin are formulas of its ends.
//! No `Geometry` section, `LocPinX` or `LocPinY` is written here: the project rule adds an inherited
//! cell only after an evaluation changes its result, which `calc` does when a member is resized.

use std::f64::consts::PI;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, CellName, CellWrite, Document, FormulaSlot, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};

use crate::draw::Problem;
use crate::draw::arrange::same_angle;
use crate::draw::read::Reader;

/// The four cells R50 counts, with the axis each follows and whether it is a size (a size lies along the shape's own axes, so a turned shape's is not tied).
const TIED: [(&str, Axis, bool); 4] = [("Width", Axis::X, true), ("Height", Axis::Y, true), ("PinX", Axis::X, false), ("PinY", Axis::Y, false)];

/// A group no longer than this (inches) along an axis has no factor to a cell: dividing by it gives a number that is noise.
const MIN_EXTENT: f64 = 1.0e-9;

/// The largest factor written, and the smallest but zero: a cell that is further from its group's size than this is kept as a value, so that the text of a
/// formula is short whatever a hostile file's numbers are.
const MAX_FACTOR: f64 = 1.0e6;
const MIN_FACTOR: f64 = 1.0e-9;

/// Which cell of the group a tied cell follows: `Width` for the cells along x, `Height` for those along y.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Axis {
    X,
    Y,
}

/// A cell of a member that is a tie to its group (`Sheet.<group>!Width*<factor>`): where it is and which of the group's cells it follows.
#[derive(Clone, Debug)]
pub(in crate::draw) struct Tie {
    at: ShapeRef,
    name: &'static str,
    axis: Axis,
}

impl Axis {
    fn cell(self) -> &'static str {
        match self {
            Axis::X => "Width",
            Axis::Y => "Height",
        }
    }
}

fn note_work(n: usize) {
    crate::tally::draw::tie_step(n);
}

/// The text of the factor that takes `extent` to `value`, when there is one: the shortest decimal that gives the same number back (the text of an `f64`
/// is never written with an exponent), `0` for nothing. `None` for a group with no extent, a number that is not finite, or a factor outside the range.
fn factor_text(value: f64, extent: f64) -> Option<String> {
    if !value.is_finite() || !extent.is_finite() || extent.abs() < MIN_EXTENT {
        return None;
    }
    let factor = value / extent;
    if factor == 0.0 {
        return Some("0".to_owned());
    }
    (factor.is_finite() && (MIN_FACTOR..=MAX_FACTOR).contains(&factor.abs())).then(|| format!("{factor}"))
}

/// Whether `source` is a tie to shape `parent` in the form this module writes and R30 gives: `Sheet.<parent>!Width` or `Sheet.<parent>!Height` times a number.
fn is_tie_to(source: &str, parent: u32) -> bool {
    let text = source.trim();
    [Axis::X, Axis::Y]
        .into_iter()
        .any(|axis| text.strip_prefix(&format!("Sheet.{parent}!{}*", axis.cell())).is_some_and(|rest| rest.trim().parse::<f64>().is_ok()))
}

/// The cell as a member of a group is to hold it, or `None` when it is to be kept as it is. `local` is the cell the member holds, `found` the cell by
/// inheritance (its value and unit when the member holds none). `parent` is the group the member came from, when it was in one.
fn tied_cell(local: Option<&Cell>, found: Option<&Cell>, group: u32, axis: Axis, extent: f64, parent: Option<u32>) -> Option<Cell> {
    // A formula the shape holds is data the file holds, unless it is a tie to the group the member has left: it is of the form written here, and the
    // member now follows its new group (it would otherwise follow one it is no longer in).
    if let Some(FormulaSlot::Local(f)) = local.map(|cell| &cell.formula)
        && !parent.is_some_and(|p| is_tie_to(&f.source, p))
    {
        return None;
    }
    let value: Value = local.and_then(|cell| cell.value.clone()).or_else(|| found.and_then(|cell| cell.value.clone()))?;
    let unit = local.and_then(|cell| cell.unit.clone()).or_else(|| found.and_then(|cell| cell.unit.clone())).unwrap_or_else(|| Arc::from("IN"));
    let factor = factor_text(value.number()?, extent)?;
    let mut cell = Cell::with_formula(&format!("Sheet.{group}!{}*{factor}", axis.cell()), Some(value));
    // The formula must have been read: a text the parser refuses is not written.
    if !matches!(&cell.formula, FormulaSlot::Local(f) if f.ast.is_ok()) {
        return None;
    }
    cell.unit = Some(unit);
    // What else the cell held (attributes the model has no field for) stays.
    if let Some(local) = local {
        cell.raw = local.raw.clone();
        cell.extra = local.extra.clone();
    }
    Some(cell)
}

/// Writes `Width`, `Height`, `PinX` and `PinY` of each of `members` (the shapes in the group `group_id`, at `group`, which came from the group
/// `parent` when they were in one) that is an instance of a master, or a member of one, as formulas of the group. → how many cells
/// were written. A guarded cell is kept as it is, and so is any cell R50 gives no form for (`docs/commands/shapes.md`, "Members made from a master",
/// lists them). The cost is a fixed number of lookups for each member.
///
/// **No cell written here is worked out again**: each keeps the number it held, which is what its formula gives, so nothing that reads it has a new
/// result, and a recalculation of the readers would only meet whatever the file's cached results differ from this evaluator's by (`calc`'s).
pub(crate) fn tie_to_group(doc: &mut Document, group_id: u32, group: &ShapeRef, members: &[ShapeRef], parent: Option<u32>) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let reader = Reader::new(doc);
        let group_sheet = SheetRef::Shape(group.clone());
        let (width, height) = (reader.number(&group_sheet, "Width"), reader.number(&group_sheet, "Height"));
        for at in members {
            note_work(1);
            let Some(shape) = doc.shape(at) else { continue };
            // An instance (the group of a master of several shapes included, which inherits from no one shape), or a shape that stands for one of a
            // master's: what R50 counts. A shape with no master holds what it holds.
            if shape.master.is_none() && !matches!(reader.resolver().master_step(at), Ok(Some(_))) {
                continue;
            }
            let sheet = SheetRef::Shape(at.clone());
            // A line's size and pin are formulas of its ends.
            if reader.is_one_d(&sheet) {
                continue;
            }
            let angle = reader.number(&sheet, "Angle");
            let aligned = same_angle(angle, 0.0) || same_angle(angle, PI);
            for (name, axis, is_size) in TIED {
                note_work(1);
                if is_size && !aligned {
                    continue;
                }
                let extent = if axis == Axis::X { width } else { height };
                let addr = CellAddr::direct(name);
                let found = reader.resolver().resolve(&sheet, &addr);
                let local = shape.sheet.cells.get(&CellName::new(name));
                let Some(cell) = tied_cell(local, found.as_ref().and_then(|f| f.value.cell), group_id, axis, extent, parent) else { continue };
                writes.push((sheet.clone(), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }));
            }
        }
    }
    if writes.is_empty() {
        return Ok(0);
    }
    let outcomes = doc.write_batch(writes)?;
    // A cell the write kept (a guard) was not written.
    Ok(outcomes.into_iter().filter(|outcome| *outcome == WriteOutcome::Written).count())
}

/// Makes each size and pin cell of `members`, shapes that are leaving the group `group_id`, whose own formula is a tie to that group's size the number it holds:
/// the shape would go on following a group it is not in (Remove from Group). Any other formula is kept, as in [`tie_to_group`]. → how many cells were written.
pub(in crate::draw) fn untie(doc: &mut Document, group_id: u32, members: &[ShapeRef]) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let reader = Reader::new(doc);
        for at in members {
            note_work(1);
            let Some(shape) = doc.shape(at) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            for name in ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"] {
                note_work(1);
                let local = shape.sheet.cells.get(&CellName::new(name));
                if !matches!(local.map(|cell| &cell.formula), Some(FormulaSlot::Local(f)) if is_tie_to(&f.source, group_id)) {
                    continue;
                }
                let addr = CellAddr::direct(name);
                let found = reader.resolver().resolve(&sheet, &addr);
                let Some(cell) = held_cell(local, found.as_ref().and_then(|f| f.value.cell)) else { continue };
                writes.push((sheet.clone(), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }));
            }
        }
    }
    if writes.is_empty() {
        return Ok(0);
    }
    let outcomes = doc.write_batch(writes)?;
    Ok(outcomes.into_iter().filter(|outcome| *outcome == WriteOutcome::Written).count())
}

/// The cells of `members`, shapes directly in the group `group_id`, that are ties to it: the cells whose own formula is of the form
/// this module writes. A cell with another formula is no tie, and a cell with none is none.
pub(in crate::draw) fn ties_to(doc: &Document, group_id: u32, members: &[ShapeRef]) -> Vec<Tie> {
    let mut found = Vec::new();
    for at in members {
        note_work(1);
        let Some(shape) = doc.shape(at) else { continue };
        for (name, axis, _) in TIED {
            note_work(1);
            let local = shape.sheet.cells.get(&CellName::new(name));
            if let Some(FormulaSlot::Local(f)) = local.map(|cell| &cell.formula)
                && is_tie_to(&f.source, group_id)
            {
                found.push(Tie { at: at.clone(), name, axis });
            }
        }
    }
    found
}

/// Writes the ties again for a group whose size is now `extent` (`Width`, `Height`): each cell of `ties` keeps the number it holds and is given the factor
/// that takes the group's new size to it (the members stay where they are while the group around them is refitted). A cell that no factor
/// can reach (a group of no extent along its axis, a factor out of range) holds its number as a value of its own: the old formula would give another number
/// once the group's size is worked out. Nothing written here is worked out again, as in [`tie_to_group`]. → how many cells were written.
pub(in crate::draw) fn retie(doc: &mut Document, group_id: u32, ties: &[Tie], extent: (f64, f64)) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::with_capacity(ties.len());
    {
        let reader = Reader::new(doc);
        for tie in ties {
            note_work(1);
            let Some(shape) = doc.shape(&tie.at) else { continue };
            let sheet = SheetRef::Shape(tie.at.clone());
            let addr = CellAddr::direct(tie.name);
            let found = reader.resolver().resolve(&sheet, &addr);
            let found = found.as_ref().and_then(|f| f.value.cell);
            let local = shape.sheet.cells.get(&CellName::new(tie.name));
            let along = if tie.axis == Axis::X { extent.0 } else { extent.1 };
            let Some(cell) = tied_cell(local, found, group_id, tie.axis, along, Some(group_id)).or_else(|| held_cell(local, found)) else { continue };
            writes.push((sheet, CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }));
        }
    }
    if writes.is_empty() {
        return Ok(0);
    }
    let outcomes = doc.write_batch(writes)?;
    Ok(outcomes.into_iter().filter(|outcome| *outcome == WriteOutcome::Written).count())
}

/// The cell as a plain value: the number it holds (its own, or the one it is found to have) and its unit, with what else it held. `None` for a cell that holds
/// no value.
fn held_cell(local: Option<&Cell>, found: Option<&Cell>) -> Option<Cell> {
    let value: Value = local.and_then(|cell| cell.value.clone()).or_else(|| found.and_then(|cell| cell.value.clone()))?;
    let unit = local.and_then(|cell| cell.unit.clone()).or_else(|| found.and_then(|cell| cell.unit.clone())).unwrap_or_else(|| Arc::from("IN"));
    let mut cell = Cell::constant(value);
    cell.unit = Some(unit);
    if let Some(local) = local {
        cell.raw = local.raw.clone();
        cell.extra = local.extra.clone();
    }
    Some(cell)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/nested/tests.rs"]
mod tests;
