//! The import card in the window: what the open of a draw.io file did beside the drawing, told in a card over it.
//!
//! The rules are `docs/commands/file.md`. **The words are the engine's**: an import answers with an `imported` field, and
//! [`diacraft_engine::import::words`] says it, the first sentence what was opened and what saving does, then one for each thing left out,
//! drawn plainly or routed again. The window keeps no copy of the sentences and never reads a class of warning: it reads the field with
//! `Imported::from_json` and shows what `words` gives, as the save note shows `across::words` (`save_note.rs`). **A card over the drawing,
//! as the save note is**, and no modal: the window keeps taking keys and the pointer. One card at a time: an import replaces the last, and
//! another drawing takes it away (`drawing_replaced`). The drawing an import makes has no file, so the Save dialog starts in the folder the
//! diagram came from while it has none; a browser has no folder to start in.

use std::path::{Path, PathBuf};

use diacraft_engine::import::{Imported, MAX_NOTES, what_changed, words};
use diacraft_engine::shown;
use egui::{Context, Rect};
use serde_json::{Value, json};

use super::note_card::NoteCard;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most characters of one sentence the window keeps: the engine's words are far shorter (the names in them are cut), so this only holds a result that is not the engine's to a limit.
const PART_CHARS: usize = 2000;

/// The most sentences the card holds: the engine's notes (at most [`MAX_NOTES`]), the first sentence and the two of the routing.
const MOST_PARTS: usize = MAX_NOTES + 3;

/// What the window keeps of an import while its card is on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImportNote {
    /// The sentences, the engine's words. Never empty.
    pub(crate) parts: Vec<String>,
    /// Which card of the window's this is (the first is 1): a card that scrolls keeps its place under this, and the next card starts at the top.
    pub(crate) serial: u64,
}

/// What the window keeps of the opens of draw.io files.
#[derive(Default)]
pub(crate) struct Imports {
    /// The card on the screen, until it is closed, another import replaces it, or another drawing takes it away.
    pub(crate) note: Option<ImportNote>,
    /// How many cards have been made in this session: each has a number of its own.
    made: u64,
    /// The folder the diagram came from, for the Save dialog of the drawing made of it, until another drawing is shown.
    folder: Option<PathBuf>,
}

impl DiacraftApp {
    /// The sentences of the import card on the screen, in the engine's words, or `None` when there is none.
    pub fn import_note(&self) -> Option<&[String]> {
        self.opening.imports.note.as_ref().map(|note| note.parts.as_slice())
    }

    /// Takes the import card away (the person closed it).
    pub(crate) fn dismiss_import_note(&mut self) {
        self.opening.imports.note = None;
    }

    /// The window state's word for the card: its sentences, or null.
    pub(crate) fn import_note_state(&self) -> Value {
        json!(self.import_note())
    }

    /// A drawing was shown that came from the file `from` (when it is known), with the `result` of its open: the card of an import is the engine's words for its `imported` field and
    /// replaces the last card, and any other drawing has none. A diagram's folder is kept for the Save dialog, unless the window has a host for files (the browser has no folder to start in).
    pub(crate) fn set_import_note(&mut self, result: &Value, from: Option<&Path>) {
        let parts = parts_of(result);
        if parts.is_empty() {
            self.forget_import_note();
            return;
        }
        let imports = &mut self.opening.imports;
        imports.made = imports.made.saturating_add(1);
        imports.note = Some(ImportNote { parts, serial: imports.made });
        let folder = from.and_then(Path::parent).filter(|dir| !dir.as_os_str().is_empty()).map(Path::to_path_buf);
        let has_host = self.has_file_host();
        self.opening.imports.folder = if has_host { None } else { folder };
    }

    /// The drawing was replaced (a New, an Open of any file): the card and the diagram's folder were about the drawing that is gone.
    pub(crate) fn forget_import_note(&mut self) {
        self.opening.imports.note = None;
        self.opening.imports.folder = None;
    }

    /// The folder the Save dialog starts in: where the diagram that made this drawing came from, while the drawing has no file; `None` for every other drawing.
    pub(crate) fn import_folder(&self) -> Option<PathBuf> {
        if self.session.path().is_some() { None } else { self.opening.imports.folder.clone() }
    }

    /// Draws the card over the drawing area `area`, its top at `top` (below the banner when there is one): the sentences as paragraphs, and a button that closes it. `share` is whether the save
    /// note is drawn under it, so that the two share the height of the area. → where the next card starts (the card's bottom and a gap), or `top` when there is none.
    pub(crate) fn import_note_overlay(&mut self, ctx: &Context, t: Tokens, area: Rect, top: f32, share: bool) -> f32 {
        let Some(note) = self.opening.imports.note.clone() else { return top };
        // The words wrap inside the room the area has, whatever its width, and the button stays beside them; what does not fit the height scrolls.
        let art = (area.width() >= 450.0).then_some((crate::Asset::ImportedFile, 64.0));
        let art_space = art.map_or(0.0, |(_, width)| width + 8.0);
        let card = NoteCard {
            id: "import_note",
            element: "import-note",
            serial: note.serial,
            parts: &note.parts,
            first: theme::font_strong(size::TAB),
            heading: None,
            art,
            words_width: (area.width() - 40.0 - 24.0 - 30.0 - art_space).clamp(120.0, 520.0),
            room: ((area.bottom() - top - 16.0 - 12.0) / if share { 2.0 } else { 1.0 }).max(80.0),
            top: egui::pos2(area.center().x, top),
            close: ("Close note", "Close"),
        };
        let (shown, dismissed) = self.note_card(ctx, t, &card);
        if dismissed {
            self.opening.imports.note = None;
        }
        shown.bottom() + 8.0
    }
}

/// The `imported` field of a result of `file.open`, or `None` for a result that has none (every file that is not an import) or one that is not the engine's.
fn imported_of(result: &Value) -> Option<Imported> {
    result.get("imported").and_then(Imported::from_json)
}

/// The sentences of the card for the result of an open: **the engine's words for the `imported` field**, each held to a limit, and **nothing** when there is no such field.
pub(crate) fn parts_of(result: &Value) -> Vec<String> {
    imported_of(result).map(|imported| words(&imported).iter().take(MOST_PARTS).map(|part| shown(part, PART_CHARS)).collect()).unwrap_or_default()
}

/// How many sentences of what changed an import has (the card's, less its first), or `None` for a result that is no import's. The list of the status bar shows the first twenty of them
/// (`file.warnings`), and says how many more there are by this count: the result's `warning_count` adds up the counts of every class, which is no count of sentences.
pub(crate) fn sentences_of(result: &Value) -> Option<u64> {
    imported_of(result).map(|imported| u64::try_from(what_changed(&imported).len()).unwrap_or(u64::MAX))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/open_note/tests.rs"]
mod tests;
