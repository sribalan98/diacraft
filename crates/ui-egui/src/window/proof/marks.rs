//! The words marked in the open text editor: what the engine found in the text as typed, and which of it is shown.
//!
//! **The word being typed is not marked until the caret leaves it**: while the last thing to happen was typing and the caret is in or at the end of a word, that
//! word has no mark. Moving the caret, selecting or clicking ends that, and coming back does not hide the mark again. Typing into a marked word makes it the word
//! being typed once more. An undo and a redo are not typing: the word they bring back is marked at once. The engine counts a word's place in the characters the shape holds, and the editor may hold a character the shape cannot
//! ([`crate::edit::is_storable`]), so the places are turned here into the editor's characters.

use std::ops::Range;

use diacraft_engine::doc::lang::{self, Tag};
use diacraft_engine::proof::EditorFinding;
use diacraft_i18n::tl;

use crate::edit::is_storable;

/// One marked word of the editor's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mark {
    /// The characters of the editor's text the word covers.
    pub chars: Range<usize>,
    /// The word.
    pub word: String,
    /// The language it was checked in.
    pub language: Option<Tag>,
    /// A word written twice in a row, the second one.
    pub repeated: bool,
}

/// How the menu of the open text was last asked for: a right press, on a marked word or off every one, or the keyboard, at the caret.
#[derive(Debug, Default)]
enum Asked {
    #[default]
    Caret,
    Press(Option<Range<usize>>),
}

/// What the open editor keeps of the check of its text.
#[derive(Debug, Default)]
pub(crate) struct EditorMarks {
    found: Vec<Mark>,
    /// The languages whose dictionary is on its way.
    loading: Vec<Tag>,
    /// The words for a dictionary of the text that will not come.
    note: Option<String>,
    /// The text and the selection as the last frame left them.
    text: String,
    selection: Option<(usize, usize)>,
    /// Where typing left the caret, while it has not moved since.
    typed: Option<usize>,
    asked: Asked,
    suggestions: Option<Kept>,
}

/// The suggestions last asked for: the word, its language and what was answered.
type Kept = (String, Tag, Vec<String>);

impl EditorMarks {
    /// The marks of an editor that opens on `text`.
    pub fn of(text: &str) -> EditorMarks {
        EditorMarks { text: text.to_owned(), ..EditorMarks::default() }
    }

    /// Follows a frame of the editor: its text and its selection (`(start, end)`, a caret where they are one). `typing` says whether a change of the text is a
    /// person's typing, not an undo, a redo or a change the menu made.
    pub fn follow(&mut self, text: &str, selection: Option<(usize, usize)>, typing: bool) {
        if self.text != text {
            self.text.clear();
            self.text.push_str(text);
            self.typed = selection.filter(|(from, to)| typing && from == to).map(|(at, _)| at);
        } else if self.selection != selection {
            self.typed = None;
        }
        self.selection = selection;
    }

    /// The editor's text was changed by the menu and not by typing: nothing is being typed.
    pub fn edited(&mut self, text: &str, selection: Option<(usize, usize)>) {
        self.follow(text, selection, false);
    }

    /// A right press on the text, on the word the characters `word` of a mark cover or off every mark.
    pub fn pressed(&mut self, word: Option<Range<usize>>) {
        self.asked = Asked::Press(word);
    }

    /// A key was pressed: a menu asked for by it is about the caret.
    pub fn keyed(&mut self) {
        self.asked = Asked::Caret;
    }

    /// The marked word the menu is about: the one a right press was on, or for the keyboard the one at the caret.
    pub(crate) fn menu_mark(&self, caret: Option<usize>) -> Option<Mark> {
        match &self.asked {
            // The press moved the caret, so the word is marked whether or not it was being typed.
            Asked::Press(word) => word.as_ref().and_then(|chars| self.all().find(|mark| mark.chars == *chars)).cloned(),
            Asked::Caret => caret.and_then(|at| self.at(at)).cloned(),
        }
    }

    /// The suggestions kept for `word` in `language`.
    pub(crate) fn kept_suggestions(&self, word: &str, language: &Tag) -> Option<Vec<String>> {
        self.suggestions.as_ref().filter(|(kept, of, _)| kept == word && of == language).map(|(.., found)| found.clone())
    }

    /// Keeps the suggestions `found` for `word` in `language`.
    pub(crate) fn keep_suggestions(&mut self, word: &str, language: &Tag, found: &[String]) {
        self.suggestions = Some((word.to_owned(), language.clone(), found.to_vec()));
    }

    /// Takes what a check found: the marks, the languages loading and the words for what will not come. → whether what is shown changed.
    pub fn take(&mut self, found: Vec<Mark>, loading: Vec<Tag>, note: Option<String>) -> bool {
        let changed = self.found != found || self.loading != loading || self.note != note;
        (self.found, self.loading, self.note) = (found, loading, note);
        changed
    }

    /// Every mark, the word being typed among them.
    pub fn all(&self) -> impl Iterator<Item = &Mark> {
        self.found.iter()
    }

    /// The marks to show, in the order of the text.
    pub fn shown(&self) -> impl Iterator<Item = &Mark> {
        self.found.iter().filter(|mark| !self.typed.is_some_and(|caret| mark.chars.start < caret && caret <= mark.chars.end))
    }

    /// The mark shown at the caret place `at`: the one whose word holds it or ends there.
    pub fn at(&self, at: usize) -> Option<&Mark> {
        self.shown().find(|mark| mark.chars.start <= at && at <= mark.chars.end)
    }

    /// What the editor says under the text: that a dictionary is on its way, else why one will not come.
    pub(crate) fn status_words(&self) -> Option<String> {
        if self.loading.is_empty() {
            return self.note.clone();
        }
        let names: Vec<String> = self.loading.iter().map(lang::english_name).collect();
        let listed = names.join(", ");
        Some(if names.len() == 1 {
            // i18n: A line under a text being edited, while the spelling dictionary of its language is fetched. {name} is the language's name in English: German (Germany).
            tl!("Loading the dictionary for {name}...").replace("{name}", &listed)
        } else {
            // i18n: As the line for one dictionary. {names} is two or more names of languages in English with commas between: German (Germany), French (France).
            tl!("Loading the dictionaries for {names}...").replace("{names}", &listed)
        })
    }
}

/// The findings, counted in the characters the shape holds and in the order of the text, as marks in the characters of the editor's `text`.
pub(crate) fn marks_of(text: &str, findings: &[EditorFinding]) -> Vec<Mark> {
    let mut marks = Vec::with_capacity(findings.len());
    let mut chars = text.chars().enumerate();
    let mut held = 0usize;
    for finding in findings {
        if finding.start >= finding.end {
            continue;
        }
        let (mut from, mut to) = (None, None);
        for (at, c) in chars.by_ref() {
            if !is_storable(c) {
                continue;
            }
            if held == finding.start {
                from = Some(at);
            }
            held = held.saturating_add(1);
            if held == finding.end {
                to = Some(at + 1);
                break;
            }
        }
        let (Some(from), Some(to)) = (from, to) else { break };
        marks.push(Mark { chars: from..to, word: finding.word.clone(), language: finding.language.clone(), repeated: finding.repeated });
    }
    marks
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/marks/tests.rs"]
mod tests;
