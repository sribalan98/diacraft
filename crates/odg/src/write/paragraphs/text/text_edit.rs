//! What a text edit changes: the paragraphs the file holds as the baseline model has them (`old`), the paragraphs of the model (`new`), and the plan that makes the one the other.

use std::collections::HashSet;

use diacraft_doc::Shape;

use super::super::runs::{self, Step, View};
use super::WORDS_UNUSED_ROW;

/// What a text edit changes: the paragraphs the file holds as the baseline model has them (`old`), the paragraphs of the model (`new`), and the plan that
/// makes the one the other. The characters of a paragraph that is kept are let go.
#[derive(Clone, Debug)]
pub(crate) struct TextEdit {
    pub old: Vec<View>,
    pub new: Vec<View>,
    pub steps: Vec<Step>,
}

impl TextEdit {
    /// The paragraphs the save writes, as the model has them: the place each has in the text after the save and what it reads as.
    pub(crate) fn written(&self) -> Vec<(usize, String)> {
        self.steps
            .iter()
            .filter_map(|s| match *s {
                Step::Edit { new, .. } | Step::Insert { new } => self.new.get(new).map(|v| (new, v.chars.clone())),
                _ => None,
            })
            .collect()
    }

    /// Whether any paragraph the save writes holds a character: a custom shape that holds text has its frame held (`draw:auto-grow-height`).
    pub(crate) fn holds_text(&self) -> bool {
        self.steps.iter().any(|s| match *s {
            Step::Edit { new, .. } | Step::Insert { new } => self.new.get(new).is_some_and(|v| !v.chars.is_empty()),
            _ => false,
        })
    }
}

/// The rows a text uses and their keys, and whether every paragraph is kept.
pub(super) fn unused_rows(old: &Shape, new: &Shape, plan: &[Step], steps: &mut u64) -> (bool, HashSet<(bool, String)>) {
    // The rows of a text that no character of it uses are not written, and the file would read as having none. With nothing else changed, a row the new
    // sheet has and the old had no like of is a format with no character to carry it (a renumbering of the rows is no such
    // row). **Beside another edit** such a row is lost the same way, and it is refused when it is a format a person sees: the `Character` row in force at a
    // paragraph with no character (a format on an empty paragraph, which sets the height of its line). A row that no marker of the text holds in force anywhere, or that only a stretch of no character inside a paragraph that has some does,
    // is no format a person sees (the engine leaves one after the characters of a formatted run are deleted), and is not refused.
    let all_kept = plan.iter().all(|s| matches!(s, Step::Keep { .. }));
    let was = runs::row_keys(&old.sheet, steps);
    let mut now = runs::row_keys(&new.sheet, steps);
    now.retain(|k| !was.contains(k));
    (all_kept, now)
}

/// Refuses the rows no character of the new text uses, unless they ride whole in DiaCraft's data.
pub(super) fn check_unused_rows(
    rows_ride: bool,
    all_kept: bool,
    new: &[View],
    now: &mut HashSet<(bool, String)>,
    steps: &mut u64,
) -> Result<(), &'static str> {
    // Rows that ride whole in DiaCraft's data (`rows_ride`): a row no character uses is kept there, and is no loss.
    if !now.is_empty() && !rows_ride {
        if all_kept {
            return Err(WORDS_UNUSED_ROW);
        }
        // A row a character of the new text has is used; what is left holds no character.
        for v in new {
            // One for the paragraph, and one for each of its runs.
            *steps = steps.saturating_add(1).saturating_add(v.runs.len() as u64);
            if let Some(p) = &v.pp {
                now.remove(&(true, p.key.clone()));
            }
            for r in &v.runs {
                if let Some(p) = &r.props {
                    now.remove(&(false, p.key.clone()));
                }
            }
        }
        if new.iter().any(|v| v.empty.as_ref().is_some_and(|p| now.contains(&(false, p.key.clone())))) {
            return Err(WORDS_UNUSED_ROW);
        }
    }
    Ok(())
}

/// What is kept is not written, and its characters are not needed again.
pub(super) fn clear_kept_chars(old: &mut [View], new: &mut [View], plan: &[Step]) {
    // What is kept is not written, and its characters are not needed again.
    for s in plan {
        if let Step::Keep { old: old_ix, new: new_ix } = *s {
            if let Some(v) = old.get_mut(old_ix) {
                v.chars = String::new();
            }
            if let Some(v) = new.get_mut(new_ix) {
                v.chars = String::new();
            }
        }
    }
}
