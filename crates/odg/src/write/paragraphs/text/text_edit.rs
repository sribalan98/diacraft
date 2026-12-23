//! What a text edit changes: the paragraphs the file holds as the baseline model has them (`old`), the paragraphs of the model (`new`), and the plan that makes the one the other.

use std::collections::HashSet;

use diacraft_doc::{Shape, Text, TextPart};

use super::super::runs::{self, Step, View};
use super::WORDS_UNUSED_ROW;

/// What a text edit changes: the paragraphs the file holds as the baseline model has them (`old`), the paragraphs of the model (`new`), and the plan that
/// makes the one the other. The characters of a paragraph that is kept are let go.
#[derive(Clone, Debug)]
pub(crate) struct TextEdit {
    pub old: Vec<View>,
    pub new: Vec<View>,
    pub steps: Vec<Step>,
    /// The new text ends in a line break that has no paragraph among `new`: DiaCraft's data says it ([`crate::ext::last_break`]).
    pub in_data: bool,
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

/// [`super::text_edit()`] **of the paragraphs that the markup has**: it has none for the line break that ends a text when DiaCraft's data says it, which it did of the text of `old` when `was_in_data`.
/// The data says it of the new text too, but for a file that has an empty paragraph there (it stays: it is a line that another program draws), a line after the last line break that has a look of its
/// own, and a text of no character. An edit of that line break alone keeps every paragraph.
pub(crate) fn text_edit_in_markup(
    old: &Shape,
    new: &Shape,
    palette: &dyn Fn(i64) -> Option<String>,
    (steps, room): (&mut u64, &mut u64),
    was_in_data: bool,
) -> Result<Option<TextEdit>, &'static str> {
    let (mut a, mut b, _) = super::views_and_plan(old, new, palette, (&mut *steps, &mut *room))?;
    let ends =
        |views: &[View]| views.len() > 1 && views.last().is_some_and(|last| last.chars.is_empty()) && views.iter().any(|v| !v.chars.is_empty());
    let own_look = |shape: &Shape| shape.text.as_deref().is_some_and(last_line_has_own_look);
    let in_data = ends(&b) && (was_in_data || !ends(&a)) && (!own_look(new) || (was_in_data && own_look(old)));
    if was_in_data {
        a.pop();
    }
    if in_data {
        b.pop();
    }
    let plan = runs::plan(&a, &b, steps);
    let (all_kept, mut now) = unused_rows(old, new, &plan, steps);
    let ride = crate::write::elements::own::text_rows_ride(&new.sheet, steps);
    check_unused_rows(ride, all_kept, &b, &mut now, steps)?;
    if all_kept && in_data == was_in_data {
        return Ok(None);
    }
    clear_kept_chars(&mut a, &mut b, &plan);
    Ok(Some(TextEdit { old: a, new: b, steps: plan, in_data }))
}

/// Whether the rows in force after the last character of the text (its last line break) are others than those the character is on: the line after it has a look, which no character shows.
fn last_line_has_own_look(text: &Text) -> bool {
    let (mut now, mut last) = ((0, 0), (0, 0));
    for part in &text.parts {
        match part {
            TextPart::Cp(ix) => now.0 = *ix,
            TextPart::Pp(ix) => now.1 = *ix,
            TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } if !chars.is_empty() => last = now,
            _ => {}
        }
    }
    now != last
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
