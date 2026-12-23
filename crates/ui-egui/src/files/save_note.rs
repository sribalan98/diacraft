//! The save note in the window: what a save across the VSDX and OpenDocument formats tells the person about the data the file carries
//! (`docs/diacraft-format.md` 7.7), and what the check after the save found.
//!
//! The words are the engine's, and the window keeps no copy: `diacraft_engine::across::words` for the result's `carried` field,
//! `diacraft_engine::check::words` for its `checked`, and for a draw.io or Excalidraw write the `written` field's.
//! **A card after the save, and no question before it**: nothing is lost (what the type has no place for rides in the file), the engine
//! knows what a save carries only from the save, and a command never opens a dialog, so a program that runs `file.save_as` reads the result.
//! The card is no modal and never blocks the save; the one question asked is the macro project the type cannot hold (`dialogs/ask.rs`).
//! A save that carries something replaces the last note, one that carries nothing takes it away, and so does another drawing. The `.odg`
//! note of what a LibreOffice save would drop is the engine's `notes`, shown once a session in the banner (`save.rs`).

use diacraft_engine::across::{Carried, Target, words};
use diacraft_engine::check::Outcome;
use diacraft_engine::drawiofile::written::{self, Written};
use diacraft_engine::file::FileFormat;
use egui::{Context, Rect};
use serde_json::{Value, json};

use super::note_card::NoteCard;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most characters of one part the window keeps: the engine's longest note is far below it (its classes are a fixed vocabulary), so this only holds a result that is not the engine's to a limit.
const PART_CHARS: usize = 2000;

/// What the window keeps of a save note while it is on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SaveNote {
    /// The file the save wrote, as the window names it.
    pub(crate) name: String,
    /// The parts of the note, the engine's words: the carried data, the macro project and objects, the signatures. Never empty.
    pub(crate) parts: Vec<String>,
    /// Which note of the window's this is (the first is 1): a note that scrolls keeps its place under this, and the next note starts at the top.
    pub(crate) serial: u64,
}

impl DiacraftApp {
    /// The parts of the save note on the screen, in the engine's words, or `None` when there is none.
    pub fn save_note(&self) -> Option<&[String]> {
        self.saving.note.as_ref().map(|note| note.parts.as_slice())
    }

    /// A save worked: the note it leaves is the one for what it carried, which replaces the last note, and is none when it carried nothing.
    pub(crate) fn set_save_note(&mut self, done: &Value) {
        let format = self.session.source().and_then(|file| file.format());
        let parts = parts_of(format, done);
        if parts.is_empty() {
            self.saving.note = None;
            return;
        }
        let name = self.display_name();
        self.show_note(name, parts);
    }

    /// An export of the file `name` worked: a diagram's summary replaces the last note. An export that has none leaves the note as it is.
    pub(crate) fn set_export_note(&mut self, done: &Value, name: &str) {
        let parts = written_parts(done);
        if !parts.is_empty() {
            self.show_note(name.to_owned(), parts);
        }
    }

    fn show_note(&mut self, name: String, parts: Vec<String>) {
        self.saving.notes_made = self.saving.notes_made.saturating_add(1);
        self.saving.note = Some(SaveNote { name, parts, serial: self.saving.notes_made });
    }

    /// The window state's word for the note: its parts, or null.
    pub(crate) fn save_note_state(&self) -> Value {
        json!(self.save_note())
    }

    /// Draws the note over the drawing area `area`, its top at `top` (below the banner when there is one): a card with a heading, each part as a paragraph, and a button that dismisses it.
    pub(crate) fn save_note_overlay(&mut self, ctx: &Context, t: Tokens, area: Rect, top: f32) {
        let Some(note) = self.saving.note.clone() else { return };
        let heading = format!("A note about {}", note.name);
        let card = NoteCard {
            id: "save_note",
            element: "save-note",
            serial: note.serial,
            parts: &note.parts,
            first: theme::font(size::TAB),
            heading: Some(&heading),
            art: None,
            // The words wrap inside the room the area has, whatever its width, and the button stays beside them; what does not fit the height scrolls.
            words_width: (area.width() - 40.0 - 24.0 - 30.0).clamp(120.0, 520.0),
            room: (area.bottom() - top - 16.0 - 16.0 - 24.0).max(80.0),
            top: egui::pos2(area.center().x, top),
            close: ("Dismiss note", "Dismiss"),
        };
        if self.note_card(ctx, t, &card).1 {
            self.saving.note = None;
        }
    }
}

/// The parts of the note for a save that wrote a file of `format`, from the save's result: **the engine's words for its `carried` field** (nothing for a file written as `.diacraft`, for a drawing with no
/// file of a format, for a result with no `carried` field or one that is none, and for a field with nothing in it), and **after them the words of its `checked` field**: what the
/// file read back differs in from the drawing, the values group, or why the check could not finish (`diacraft_engine::check::words`). A save that was not checked (a `.diacraft` written from a
/// `.diacraft` drawing, say) has `checked` null and adds nothing. **Empty** when both have nothing to say. A write of a diagram answers `written` instead, whose sentences are the engine's too.
pub(crate) fn parts_of(format: Option<FileFormat>, result: &Value) -> Vec<String> {
    let mut parts = written_parts(result);
    parts.extend(carried_parts(format, result));
    if let Some(outcome) = result.get("checked").and_then(Outcome::from_json) {
        parts.extend(diacraft_engine::check::words(&outcome).iter().map(|part| diacraft_engine::shown(part, PART_CHARS)));
    }
    parts
}

/// The sentences of the summary of a diagram's write (the engine's words for its `written` field), each held to a limit, or none for a result with no such field.
fn written_parts(result: &Value) -> Vec<String> {
    let Some(written) = result.get("written").and_then(Written::from_json) else { return Vec::new() };
    written::words(&written).iter().map(|part| diacraft_engine::shown(part, PART_CHARS)).collect()
}

/// The parts of the note for the data the file carries (the engine's words for the `carried` field).
fn carried_parts(format: Option<FileFormat>, result: &Value) -> Vec<String> {
    let target = match format {
        Some(FileFormat::Vsdx) => Target::Vsdx,
        Some(FileFormat::Odg) => Target::Odg,
        Some(FileFormat::Diacraft | FileFormat::Drawio | FileFormat::Excalidraw) | None => return Vec::new(),
    };
    let Some(carried) = result.get("carried").and_then(Carried::from_json) else { return Vec::new() };
    words(target, &carried).iter().map(|part| diacraft_engine::shown(part, PART_CHARS)).collect()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/save_note/tests.rs"]
mod tests;
