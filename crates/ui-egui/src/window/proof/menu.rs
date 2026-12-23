//! The spelling rows of the menu an open text shows for a right click or Shift+F10 on a marked word.
//!
//! For a word no dictionary knows: up to five suggestions, or a greyed line that says there are none, then Ignore All and Add to Dictionary. For a word written twice:
//! one row, Delete Repeated Word, which takes the second word and the white space before it. A suggestion and a delete change the editor's own characters, each as one
//! step of the editor's own undo, so Ctrl+Z puts the word back and the whole edit is one step of the drawing when it ends. Ignore All and Add to Dictionary are the
//! engine's commands: they change no drawing and leave the editor open.
//!
//! The open text's menu (`edit/typing/text_menu.rs`) calls [`DiacraftApp::spelling_menu_rows`] for the rows that stand above its own.

use std::ops::Range;

use diacraft_engine::doc::lang::Tag;
use diacraft_i18n::tl;
use egui::{Align2, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The rows of one marked word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SpellingRows {
    /// The characters of the editor's text the word covers.
    pub chars: Range<usize>,
    pub word: String,
    pub repeated: bool,
    /// None for a repeated word.
    pub suggestions: Vec<String>,
}

/// What a person chose on the rows.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Choice {
    Replace(String),
    IgnoreAll,
    AddToDictionary,
    DeleteRepeated,
    /// Ignore, for the repeated word: this place is passed over until the drawing is closed.
    IgnoreOnce,
    /// Opens the Spelling window at the word.
    Spelling,
}

impl DiacraftApp {
    /// Draws into the menu `ui` the rows of the marked word the menu is about, and does what a person picks. Draws nothing when the menu is not on a marked word.
    pub(crate) fn spelling_menu_rows(&mut self, ui: &mut Ui) {
        let Some(rows) = self.spelling_rows() else { return };
        let t = Tokens::get(ui.ctx());
        let mut choice = None;
        if rows.repeated {
            if self.spelling_row(ui, &t, tl!("Delete Repeated Word"), true, "spelling.delete") {
                choice = Some(Choice::DeleteRepeated);
            }
            // A new text box has no shape in the drawing yet, so there is no place to pass over.
            if self.edited_text_shape().is_some() && self.spelling_row(ui, &t, tl!("Ignore"), true, "spelling.ignore") {
                choice = Some(Choice::IgnoreOnce);
            }
        } else {
            if rows.suggestions.is_empty() {
                self.spelling_row(ui, &t, tl!("No suggestions"), false, "spelling.none");
            }
            for (n, suggestion) in rows.suggestions.iter().enumerate() {
                if self.spelling_row(ui, &t, suggestion, true, &format!("spelling.suggestion.{n}")) {
                    choice = Some(Choice::Replace(suggestion.clone()));
                }
            }
            ui.separator();
            if self.spelling_row(ui, &t, tl!("Ignore All"), true, "spelling.ignoreAll") {
                choice = Some(Choice::IgnoreAll);
            }
            if self.spelling_row(ui, &t, tl!("Add to Dictionary"), true, "spelling.addToDictionary") {
                choice = Some(Choice::AddToDictionary);
            }
        }
        if self.spelling_row(ui, &t, tl!("Spelling..."), true, "spelling.window") {
            choice = Some(Choice::Spelling);
        }
        ui.separator();
        if let Some(choice) = choice {
            ui.close();
            self.choose_spelling(ui.ctx(), &rows, choice);
        }
    }

    /// One row of the menu, as tall as the menu's own, its words in line with theirs: whether it was picked.
    fn spelling_row(&mut self, ui: &mut Ui, t: &Tokens, label: &str, enabled: bool, name: &str) -> bool {
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), sense);
        widgets::name_button(&row, enabled, label);
        widgets::paint_button_bg(ui, rect, &row, enabled, false, t, 3);
        let at = pos2(rect.left() + 30.0, rect.center().y);
        ui.painter().text(at, Align2::LEFT_CENTER, label, theme::font(size::LABEL), widgets::label_colour(t, enabled));
        self.note(format!("menu.{name}"), rect, enabled);
        enabled && row.clicked()
    }

    /// The rows of the word the menu of the open text is about, with its suggestions, which are asked for once a word.
    fn spelling_rows(&mut self) -> Option<SpellingRows> {
        let mark = self.editor_marks().and_then(|(marks, caret)| marks.menu_mark(caret))?;
        let suggestions = match &mark.language {
            Some(language) if !mark.repeated => self.suggestions_for(&mark.word, language),
            _ => Vec::new(),
        };
        Some(SpellingRows { chars: mark.chars, word: mark.word, repeated: mark.repeated, suggestions })
    }

    /// The suggestions for `word` in `language`, kept while the menu asks for the same word again.
    fn suggestions_for(&mut self, word: &str, language: &Tag) -> Vec<String> {
        if let Some(kept) = self.editor_marks().and_then(|(marks, _)| marks.kept_suggestions(word, language)) {
            return kept;
        }
        // The menu's five are the command's own count.
        let params = json!({"word": word, "language": language.as_str()});
        let found: Vec<String> = match self.session.execute("spelling.suggest", &params) {
            Ok(answer) => answer["suggestions"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect(),
            Err(e) => {
                log::warn!("no suggestions: {e}");
                Vec::new()
            }
        };
        if let Some((marks, _)) = self.editor_marks() {
            marks.keep_suggestions(word, language, &found);
        }
        found
    }

    /// Does what a person picked on the rows.
    fn choose_spelling(&mut self, ctx: &egui::Context, rows: &SpellingRows, choice: Choice) {
        match choice {
            Choice::Replace(with) => {
                self.replace_in_editor(ctx, rows.chars.clone(), &rows.word, &with);
            }
            Choice::DeleteRepeated => {
                if let Some(range) = self.edited_text().map(|text| repeat_range(text, &rows.chars)) {
                    self.replace_in_editor(ctx, range, "", "");
                }
            }
            Choice::IgnoreAll => self.run_spelling_command("spelling.ignore_all", &rows.word),
            Choice::AddToDictionary => self.run_spelling_command("dictionary.add_word", &rows.word),
            Choice::IgnoreOnce => {
                if let Err(why) = self.pass_over_editor_word(&rows.chars, &rows.word) {
                    self.set_notice(&why);
                }
            }
            Choice::Spelling => self.open_spelling_at_word(rows.chars.start),
        }
        ctx.request_repaint();
    }

    /// Runs Ignore All or Add to Dictionary on `word`, and says what was not saved.
    fn run_spelling_command(&mut self, id: &str, word: &str) {
        match self.execute(id, &json!({"word": word})) {
            Ok(answer) => {
                if let Some(why) = answer["save_error"].as_str() {
                    self.set_notice(&format!("the word was added for now and could not be saved: {why}"));
                }
            }
            Err(e) => self.set_notice(&e.to_string()),
        }
    }
}

/// The characters Delete Repeated Word takes: the second word `word` of `text`, with the white space before it that is not a line break.
pub(crate) fn repeat_range(text: &str, word: &Range<usize>) -> Range<usize> {
    let before: Vec<char> = text.chars().take(word.start).collect();
    let spaces = before.iter().rev().take_while(|c| c.is_whitespace() && **c != '\n').count();
    word.start - spaces..word.end
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/menu/tests.rs"]
mod tests;
