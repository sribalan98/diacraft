//! How the text editor reads a paragraph that reads right to left.
//!
//! **What does the work.** The editor is egui's text edit, and the egui the window uses is the suite's fork, whose galley already shapes right-to-left runs, orders each row
//! visually, puts the caret and the pointer's hit on the screen's side, moves Left and Right by the screen and takes an input method's composition as any other text
//! (the fork's egui patches). The rows and the places of the characters are the renderer's (`text_view.rs`), which lays the text out with the shape's own
//! alignment and indents, as the page draws it. What the galley is told is which way the paragraphs read ([`EditorLook`]: the cell `Flags`, never guessed from the first letter,
//! where the paragraphs agree). Home and End in the galley go to the edges of a row on the screen, which are not the first and the last character of a row that holds both
//! directions, so the editor takes those two keys itself ([`logical_home_and_end`]). **Text with no right-to-left paragraph and no right-to-left letter has no look at all**
//! ([`editor_look`] gives `None`): its rows read left to right and Home and End are egui's.

use diacraft_engine::formatting::{Direction, EditorParagraph};
use egui::epaint::text::TextDirection;
use egui::text::{CCursor, CCursorRange, CharIndex, Galley};
use egui::text_edit::TextEditState;
use egui::{Context, Event, Id, Key};

/// How the rows of a text are read in the editor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) struct EditorLook {
    /// The base direction of every paragraph: from the cells where they agree, each paragraph's own first strong letter where they do not.
    pub direction: TextDirection,
}

/// Whether `c` belongs to a script written right to left or marks text as running that way: Hebrew, Arabic, Syriac, Thaana, N'Ko, Samaritan and Mandaic with their
/// extensions and presentation forms, the scripts of the planes beyond, and the right-to-left mark and embeddings.
pub(in crate::edit) fn is_right_to_left(c: char) -> bool {
    matches!(u32::from(c), 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF | 0x200F | 0x202B | 0x202E | 0x2067)
}

/// How the editor reads `text` when its paragraphs are `paragraphs` (as the engine reads them for the text being edited), or `None` for text that reads left to right: **only
/// text with a paragraph that reads right to left, or a right-to-left letter, has a look.**
pub(in crate::edit) fn editor_look(paragraphs: &[EditorParagraph], text: &str) -> Option<EditorLook> {
    let flagged = paragraphs.iter().any(|p| p.direction == Direction::RightToLeft);
    if !flagged && !text.chars().any(is_right_to_left) {
        return None;
    }
    // One job has one base direction: the cells' where every paragraph has the same, else each paragraph's first strong letter. A box not yet made has none, and reads left to right.
    let first = paragraphs.first().map_or(Direction::LeftToRight, |p| p.direction);
    let direction = match (paragraphs.iter().all(|p| p.direction == first), first) {
        (false, _) => TextDirection::Auto,
        (true, Direction::LeftToRight) => TextDirection::LeftToRight,
        (true, Direction::RightToLeft) => TextDirection::RightToLeft,
    };
    Some(EditorLook { direction })
}

/// The place of the first and of the last character of the row of `cursor` in `galley`, in the text's own order: where Home and End go. The row's characters are
/// a stretch of the text however the row is ordered on the screen, so **the first is where the row's text starts and the last where it ends, whichever side of the
/// row each is on** (the end of a left-to-right row that finishes in Hebrew is in the middle of it). The galley's own Home and End go to the row's edges on the
/// screen, which are the same places only where the row reads one way.
pub(in crate::edit) fn row_ends(galley: &Galley, cursor: &CCursor) -> (CCursor, CCursor) {
    let row = galley.layout_from_cursor(*cursor).row;
    let before: usize = galley.rows.iter().take(row).map(|placed| placed.char_count_including_newline().0).fold(0, usize::saturating_add);
    let length = galley.rows.get(row).map_or(0, |placed| placed.char_count_excluding_newline().0);
    // The start sticks to the character after it and the end to the one before it, so that at the break of a wrapped row each is drawn on its own row.
    (CCursor { index: CharIndex(before), prefer_next_row: true }, CCursor { index: CharIndex(before.saturating_add(length)), prefer_next_row: false })
}

/// Home and End, as the box has them: with or without Shift, to [`row_ends`] of the caret, taken from the keys before the text edit sees them (Ctrl with either is the
/// start and the end of the whole text, which are the galley's own, and so is any other chord). `galley` is the last frame's, which is the text's as long as the keys
/// come in a frame of their own.
pub(in crate::edit) fn logical_home_and_end(ctx: &Context, field: Id, galley: &Galley) {
    // Taken by hand: `consume_key` with no modifiers would take Shift with the key too (it matches logically).
    let mut taken: Vec<(Key, bool)> = Vec::new();
    ctx.input_mut(|input| {
        input.events.retain(|event| match event {
            Event::Key { key: key @ (Key::Home | Key::End), pressed: true, modifiers, .. }
                if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) =>
            {
                taken.push((*key, modifiers.shift));
                false
            }
            _ => true,
        });
    });
    for (key, shift) in taken {
        let mut state = TextEditState::load(ctx, field).unwrap_or_default();
        let Some(range) = state.cursor.range(galley) else { continue };
        let (start, end) = row_ends(galley, &range.primary);
        let to = if key == Key::Home { start } else { end };
        let moved = if shift { CCursorRange { primary: to, secondary: range.secondary, h_pos: None } } else { CCursorRange::one(to) };
        state.cursor.set_char_range(Some(moved));
        state.store(ctx, field);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/typing/bidi_text/tests.rs"]
mod tests;
