//! The run of an item whose formula sets cells: the formula is worked out once, its writes are made on a copy of the
//! drawing the caller drops on an error, and what they changed is worked out and routed as after a write of the ShapeSheet window.
//!
//! `diacraft_calc::action_calls` holds the order of the writes and of the commands. Nothing here reaches outside the drawing, and nothing calls this but the choice of an item.

use std::collections::{BTreeMap, HashSet};

use diacraft_calc::rules::MAX_SETF_WRITES;
use diacraft_calc::{ActionCalls, Budget, CellAddress, EvalOptions};
use diacraft_doc::{CellAddr, Document, Owner, RowKey, SheetRef};

use super::Effect;
use crate::draw::{Problem, layers, require_shape, sheet};

/// What the writes of an item left to do and to say.
#[derive(Debug, Default)]
pub(crate) struct Ran {
    /// The commands the formula asks for, to be run after its writes in this order.
    pub commands: Vec<Effect>,
    /// What was not done, in words.
    pub notes: Vec<String>,
}

/// Sets the cells the `Action` formula of the row `row` of shape `id` of `page` asks for. Refused in words when nothing it asks for can be done.
pub(crate) fn run(doc: &mut Document, (page, id): (u32, u32), row: &str, options: &EvalOptions) -> Result<Ran, Problem> {
    let own = SheetRef::Shape(require_shape(doc, page, id)?);
    let at = CellAddress::new(own.clone(), CellAddr::in_row("Actions", None, RowKey::name(row), "Action"));
    let mut calls =
        diacraft_calc::action_calls(doc, &at, options, &Budget::default()).ok_or_else(|| Problem::failed("the item has no formula to run"))?;
    if calls.exhausted() {
        return Err(Problem::failed("the item's formula takes too long to work out: nothing was changed"));
    }
    let barred = leave_out_locked(doc, &own, &mut calls)?;
    let mut commands: Vec<Effect> = calls.commands().iter().copied().filter_map(Effect::of_command_id).collect();
    let mut notes = Vec::new();
    notes.extend(counted(calls.failed(), "failed and changed no cell: the cell it names is not there, or its formula cannot be worked out"));
    notes.extend(counted(barred, "left out: the shape it sets a cell of is on a locked layer"));
    if calls.targets().next().is_none() && commands.is_empty() {
        if calls.in_error() && notes.is_empty() {
            notes.push("its formula comes to an error".to_owned());
        }
        return if notes.is_empty() { Ok(Ran::default()) } else { Err(Problem::failed(format!("nothing was changed: {}", notes.join("; ")))) };
    }
    let before = doc.clone();
    let done = calls.write(doc);
    crate::setf_note::note_dropped(done.dropped);
    notes.extend(counted(done.refused, "refused: the sheet cannot take the cell"));
    // One choice does at most as many things as one edit makes `SETF` writes.
    let room = MAX_SETF_WRITES.saturating_sub(done.written.len());
    let past = u64::try_from(commands.len().saturating_sub(room)).unwrap_or(u64::MAX);
    commands.truncate(room);
    notes.extend(counted(past, &format!("left out: one choice of an item does at most {MAX_SETF_WRITES} things")));
    sheet::work_out_cells(doc, &before, done.written)?;
    Ok(Ran { commands, notes })
}

/// How many calls came to `what`, in words; none for no call.
fn counted(calls: u64, what: &str) -> Option<String> {
    match calls {
        0 => None,
        1 => Some(format!("1 call of the item {what}")),
        n => Some(format!("{n} calls of the item {what}")),
    }
}

/// Takes out the writes to shapes of pages, other than the item's own, that are on a locked layer. → how many calls that was. The shapes of a page are asked
/// for their layers together, in one walk of it ([`layers::locked_of`]).
fn leave_out_locked(doc: &Document, own: &SheetRef, calls: &mut ActionCalls) -> Result<u64, Problem> {
    // The sheets the calls write, by page and by the `ID` of the shape.
    let mut wanted: BTreeMap<u32, BTreeMap<u32, Vec<SheetRef>>> = BTreeMap::new();
    for target in calls.targets() {
        let SheetRef::Shape(at) = &target.sheet else { continue };
        let Owner::Page(page) = at.owner else { continue };
        if target.sheet == *own {
            continue;
        }
        let Some(shape) = doc.shape(at) else { continue };
        wanted.entry(page).or_default().entry(shape.id).or_default().push(target.sheet.clone());
    }
    let mut locked: HashSet<SheetRef> = HashSet::new();
    for (page, mut sheets) in wanted {
        let ids: Vec<u32> = sheets.keys().copied().collect();
        for (id, _) in layers::locked_of(doc, page, &ids, ids.len())? {
            locked.extend(sheets.remove(&id).unwrap_or_default());
        }
    }
    Ok(calls.leave_out(|target| locked.contains(&target.sheet)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/behavior/actions/set_cells/tests.rs"]
mod tests;
