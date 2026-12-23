//! The person's editing languages as the session holds them: what a new drawing is made in, and what `language.list` puts first.
//!
//! A program that keeps the person's settings gives the session a copy of `[language] editing` when it starts and again when the person changes it, as it does for Apply Theme to New
//! Shapes, and takes back what `language.editing` changed ([`Session::take_editing_change`]). A session that is given none (a program run with no profile, a test) has no preferred
//! language: a new drawing is then made in `en-US`.

use std::sync::Arc;

use diacraft_doc::lang::{self, Tag};
use diacraft_prefs::MAX_EDITING_LANGUAGES;

use super::Session;
use crate::language::Held;

/// The editing languages, the first the preferred one, each a well-formed tag in canonical case and none twice.
#[derive(Clone, Debug, Default)]
pub(super) struct Editing {
    tags: Vec<Tag>,
    /// A command changed the list and the program that keeps the settings has not taken it.
    changed: bool,
}

impl Session {
    /// Sets the person's editing languages, the first the preferred one. A text that is no language tag, one that repeats an earlier one and every one past the
    /// [`MAX_EDITING_LANGUAGES`] a person keeps are left out. A setting of the person: no undo step, and no drawing is changed.
    pub fn set_editing_languages(&mut self, languages: &[String]) {
        let mut tags: Vec<Tag> = Vec::new();
        for text in languages {
            if tags.len() >= MAX_EDITING_LANGUAGES {
                break;
            }
            if let Ok(tag) = lang::parse(text)
                && !lang::is_no_language(tag.as_str())
                && !tags.contains(&tag)
            {
                tags.push(tag);
            }
        }
        lang::set_preferred_language(tags.first().cloned());
        self.editing = Editing { tags, changed: false };
    }

    /// Makes `tags`, which the caller has checked, the editing languages because a command asked, so that the program that keeps the person's settings saves them. → whether
    /// they differ from what the session held.
    pub(crate) fn change_editing_languages(&mut self, tags: Vec<Tag>) -> bool {
        if self.editing.tags == tags {
            return false;
        }
        lang::set_preferred_language(tags.first().cloned());
        self.editing = Editing { tags, changed: true };
        true
    }

    /// Puts back the editing languages a failed command had changed, and the preferred language with them.
    pub(super) fn put_back_editing(&mut self, editing: Editing) {
        if self.editing.tags != editing.tags {
            lang::set_preferred_language(editing.tags.first().cloned());
        }
        self.editing = editing;
    }

    /// The editing languages as a command left them, once, when a command changed them: what the program that keeps the person's settings saves.
    pub fn take_editing_change(&mut self) -> Option<Vec<String>> {
        if !std::mem::take(&mut self.editing.changed) {
            return None;
        }
        Some(self.editing.tags.iter().map(|tag| tag.as_str().to_owned()).collect())
    }

    /// The person's editing languages, the first the preferred one; none for a session that was given none.
    pub fn editing_languages(&self) -> &[Tag] {
        &self.editing.tags
    }

    /// The preferred editing language: the first of [`Session::editing_languages`].
    pub fn preferred_language(&self) -> Option<&Tag> {
        self.editing.tags.first()
    }

    /// The language a new drawing is made in: the preferred editing language, and `en-US` for a session that was given none.
    pub(crate) fn new_drawing_language(&self) -> Tag {
        self.preferred_language().cloned().unwrap_or_else(lang::fallback_language)
    }

    /// What the open drawing holds of languages and kinds of text, read once for each revision of each drawing (`language/held.rs`); `None` with no drawing open.
    pub(crate) fn held_languages(&mut self) -> Option<Arc<Held>> {
        let state = self.state.as_ref()?;
        if let Some(kept) = self.drawing_languages.get(&state.doc, self.revision) {
            return Some(kept);
        }
        let held = Arc::new(Held::read(&state.doc));
        self.drawing_languages.put(&state.doc, self.revision, Arc::clone(&held));
        Some(held)
    }
}
