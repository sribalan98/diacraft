//! The phases of carrying the zero-width elements of a text edit over to the new paragraphs.

use std::collections::HashMap;

use crate::write::elements::frame::Editor;
use crate::write::paragraphs::runs::Step;
use crate::write::paragraphs::zero::{self, Landed, Zero};
use crate::write::{SaveNote, WriteError, WriteWork};

use super::{EditPlan, TextEdit};

/// Carries the elements over to where the new text has them, block by block, giving what landed and the fields whose characters changed.
pub(super) fn land_blocks(
    edit: &TextEdit,
    plans: &[Option<EditPlan>],
    anchors: &HashMap<usize, Vec<Zero>>,
    work: &mut WriteWork,
) -> Result<(Vec<Landed>, Vec<&'static str>), WriteError> {
    let steps = &edit.steps;
    // A paragraph the plan keeps, or edits in place, and its number in the file.
    let boundary = |k: usize| -> Option<usize> {
        match (steps.get(k)?, plans.get(k)) {
            (Step::Keep { old, .. }, _) => Some(*old),
            (Step::Edit { old, .. }, Some(Some(EditPlan::InPlace { .. }))) => Some(*old),
            _ => None,
        }
    };
    let mut landed: Vec<Landed> = Vec::new();
    let mut plain: Vec<&'static str> = Vec::new();
    let (mut k, mut before) = (0usize, None);
    while k < steps.len() {
        if let Some(old) = boundary(k) {
            before = Some(old);
            k += 1;
            continue;
        }
        // The block: the steps up to the next paragraph kept, and whether it takes out or rewrites a paragraph that holds an element.
        let mut end = k;
        let mut holds = false;
        while end < steps.len() && boundary(end).is_none() {
            if let Some(Step::Edit { old, .. } | Step::Remove { old }) = steps.get(end) {
                holds |= anchors.contains_key(old);
            }
            work.order_steps = work.order_steps.saturating_add(1);
            end += 1;
        }
        if holds {
            let mut old_side: Vec<(usize, &str)> = Vec::new();
            let mut new_side: Vec<(usize, &str)> = Vec::new();
            let mut new_fields: Vec<&[zero::FieldAt]> = Vec::new();
            // A block of steps that is not in the plan is a fault, and not a block with no paragraph in it: the elements of its paragraphs would be lost.
            let block_steps = steps.get(k..end).ok_or(WriteError::Mismatch("a block of the plan that is not in the plan"))?;
            for step in block_steps {
                if let Step::Edit { old, .. } | Step::Remove { old } = *step {
                    old_side.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: old as u64 })?;
                    old_side.push((old, edit.old.get(old).map_or("", |v| v.chars.as_str())));
                }
                if let Step::Edit { new, .. } | Step::Insert { new } = *step {
                    new_side.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: new as u64 })?;
                    new_fields.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: new as u64 })?;
                    new_side.push((new, edit.new.get(new).map_or("", |v| v.chars.as_str())));
                    new_fields.push(edit.new.get(new).map_or(&[], |v| v.fields.as_slice()));
                }
            }
            let after = boundary(end);
            let block = zero::Block { old: &old_side, new: &new_side, new_fields: &new_fields, before, after };
            let mut compared = 0u64;
            zero::land(&block, anchors, &mut compared, &mut landed, &mut plain).map_err(WriteError::Unsupported)?;
            work.zero_steps = work.zero_steps.saturating_add(compared);
        }
        k = end;
    }
    Ok((landed, plain))
}

/// One note for each kind of field the shape had written as plain text, and not one for each field.
pub(super) fn note_fields(ed: &mut Editor<'_, '_>, plain: Vec<&'static str>, who: (usize, u32)) -> Result<(), WriteError> {
    // One note for each kind of field the shape had written as plain text, and not one for each field: a text can hold a million of them, and the note says the
    // same for all. The kinds are the standard's names for a field (the table of `zero::FIELDS`), so a shape has at most
    // that many notes.
    let mut said: Vec<&'static str> = Vec::new();
    for element in plain {
        if said.contains(&element) {
            continue;
        }
        said.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the notes of a save", max: 0 })?;
        said.push(element);
        ed.notes.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the notes of a save", max: 0 })?;
        ed.notes.push(SaveNote::FieldWritten { page: who.0, shape: who.1, element });
    }
    Ok(())
}
