//! The cells of an end glued to the whole of a shape, as the reference application writes them (`docs/commands/connectors.md`, "The
//! whole of a shape"; `_WALKGLUE`-R1, R2 and `_XFTRIGGER`-R1).
//!
//! The end holds a `Connect` row with `ToPart` 3, `_WALKGLUE(<own trigger>,<other trigger>,WalkPreference)` in both its cells, and
//! `_XFTRIGGER(Sheet.<target>!EventXFMod)` in its trigger cell, which holds 2 while the end is glued. The reference application rebuilds glue from
//! the formulas of the end cells when it loads a file, and drops a `Connect` row whose end cell holds none, so DiaCraft writes them; point glue stays
//! `PAR` and `PNT` formulas. DiaCraft cannot work out `_WALKGLUE`: it keeps the formula and writes the end's value by its own rule (`glue.rs`),
//! so a connector made here and one read from a file are the same to every command.

use std::collections::HashMap;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Page, Shape, Value};

use crate::draw::connectors::Which;
use crate::stencil::number_text;

/// The cached value of the trigger of an end that is glued (2 marks a glued end).
const GLUED: &str = "2";

/// The call a trigger holds when the shape it named is deleted: the application writes `_XFTRIGGER(REF())` and leaves the value as it was (`_XFTRIGGER`-R1 and R2, which count it in
/// files).
const DELETED: &str = "_XFTRIGGER(REF())";

/// The formula of the two end cells of the end `which`: its own trigger first, then the other end's, then `WalkPreference` (`_WALKGLUE`-R1).
pub(crate) fn end_formula(which: Which) -> &'static str {
    match which {
        Which::Begin => "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)",
        Which::End => "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)",
    }
}

/// The name of the trigger cell of the end `which`.
pub(crate) fn trigger_name(which: Which) -> &'static str {
    match which {
        Which::Begin => "BegTrigger",
        Which::End => "EndTrigger",
    }
}

/// The formula of the trigger of an end glued to shape `target`: a call that names the target's `EventXFMod` by its `Sheet.` prefix (`_XFTRIGGER`-R1).
pub(crate) fn trigger_formula(target: u32) -> String {
    format!("_XFTRIGGER(Sheet.{target}!EventXFMod)")
}

/// An end cell of the end `which` glued to the whole of a shape: the formula, and the place `value` as its result, a length with no unit (`_WALKGLUE`-R2). `value` is the place the
/// engine put the end at; the next change to the shape it is glued to puts it again (`glue.rs`).
pub(crate) fn end_cell(which: Which, value: f64) -> Cell {
    Cell::with_formula(end_formula(which), Some(Value::from_text(&number_text(value))))
}

/// The trigger cell of an end glued to the whole of shape `target`: the formula, and 2, a plain number with no unit (`_XFTRIGGER`-R2).
pub(crate) fn trigger_cell(target: u32) -> Cell {
    Cell::with_formula(&trigger_formula(target), Some(Value::from_text(GLUED)))
}

/// The trigger cell `cell` of an end whose shape `gone` is deleted: the call that named the shape names none now (`_XFTRIGGER(REF())`), and the cell is as it was otherwise. `None` when the
/// cell does not hold the call [`trigger_formula`] makes of `gone`: another formula is not the glue's to rewrite.
pub(crate) fn trigger_after_delete(cell: &Cell, gone: u32) -> Option<Cell> {
    if cell.formula.text() != Some(trigger_formula(gone).as_str()) {
        return None;
    }
    let mut out = cell.clone();
    out.formula = Cell::with_formula(DELETED, None).formula;
    Some(out)
}

// ---- the glue a drawing holds as plain values ---------------------------------------------------------------------------------------------

/// The shapes a page's connectors are glued to as a whole, by connector: for each, the target of the begin and of the end (`ToPart` 3), in that order. A connector with no such end is not in
/// the map.
pub(crate) fn whole_ends(page: &Page) -> HashMap<u32, [Option<u32>; 2]> {
    let mut ends: HashMap<u32, [Option<u32>; 2]> = HashMap::new();
    for row in page.connects.iter().filter(|c| c.to_part == Some(crate::draw::glue::WHOLE_SHAPE)) {
        let end = match row.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => 0,
            Some("EndX" | "EndY") => 1,
            _ => continue,
        };
        if let Some(slot) = ends.entry(row.from_sheet).or_default().get_mut(end) {
            slot.get_or_insert(row.to_sheet);
        }
    }
    ends
}

/// Whether a cell is a plain place: a local number with no formula, no error, no attribute of its own and no content beside the value.
fn is_plain_place(cell: &Cell) -> bool {
    matches!(cell.formula, FormulaSlot::Absent)
        && cell.error.is_none()
        && cell.raw.is_empty()
        && cell.extra.is_none()
        && cell.value.as_ref().and_then(Value::number).is_some()
}

/// The shape given the glue formulas of the ends that are glued to the whole of a shape (`ends`: the target of its begin and of its end, from [`whole_ends`]) and hold plain places, as
/// the application needs them: `_WALKGLUE` in the end cell that holds none, with its place as the result, and the trigger naming the target where the end has no
/// formula of its own there. A connector read from an `.odg` file (gives a whole-shape end plain values) or from a draw.io diagram has such ends,
/// and so has a file of another program that wrote none: **the caller says whose shape this is** (a save across to a VSDX type gives them to a connector of DiaCraft's, the route marker, and
/// not to a file's own); a drawing's own formulas, a file's `_WALKGLUE` among them, are left as they are. A save into a VSDX file that writes it again (`cmd/file.rs`)
/// gives them as a save across does. `None` when the shape needs none.
pub(crate) fn dress_shape(shape: &Shape, ends: &[Option<u32>; 2]) -> Option<Shape> {
    let mut own: Option<Shape> = None;
    for (which, target) in [Which::Begin, Which::End].into_iter().zip(ends) {
        let Some(target) = *target else { continue };
        let mut cells: Vec<(&str, Cell)> = Vec::new();
        for name in [which.x_cell(), which.y_cell()] {
            if let Some(cell) = shape.sheet.cell(name).filter(|c| is_plain_place(c)) {
                cells.push((name, Cell::with_formula(end_formula(which), cell.value.clone())));
            }
        }
        if cells.is_empty() {
            continue;
        }
        let held = shape.sheet.cell(trigger_name(which));
        if held.is_none_or(|c| matches!(c.formula, FormulaSlot::Absent)) {
            let mut trigger = trigger_cell(target);
            // What DiaCraft does not know in a cell with no formula is kept.
            if let Some(held) = held {
                trigger.raw = held.raw.clone();
                trigger.extra = held.extra.clone();
            }
            cells.push((trigger_name(which), trigger));
        }
        let copy = own.get_or_insert_with(|| shape.clone());
        let mut counted = copy.counted_sheet();
        for (name, cell) in cells {
            // A sheet at the most cells it may hold takes no more: the shape is then left as it is, with its plain ends.
            if counted.set_cell(&CellAddr::direct(name), cell).is_err() {
                return None;
            }
        }
    }
    own
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/walkglue/tests.rs"]
mod tests;
