//! The person's settings that a command may change in the session and that a failed command puts back.

use std::collections::HashMap;
use std::sync::Arc;

use super::Session;
use super::languages::Editing;
use crate::data_refresh::Yes;

/// The settings as a top-level command found them: the comment author, Apply Theme to New Shapes, the editing languages and the data files said to be read. The proofing
/// options and the dictionaries are not here: they are saved to the person's files, so a batch refuses the commands that change them.
pub(super) struct PersonalSettings {
    comment_author: (String, String),
    apply_theme_to_new_shapes: bool,
    editing: Editing,
    trusted: Arc<HashMap<Box<str>, Yes>>,
}

impl Session {
    /// Takes the data files said to be read from `from`, a session this one takes the place of (a file opened in the window): a yes holds for the session, whatever drawing it has.
    /// A program's goes with the folders it was kept to.
    pub fn carry_trusted_files_from(&mut self, from: &Session) {
        self.data_files.put_back_trusted(from.data_files.trusted_files());
    }

    /// The settings as they are, for a command that fails to put back.
    pub(super) fn personal_settings(&self) -> PersonalSettings {
        PersonalSettings {
            comment_author: self.comment_author.clone(),
            apply_theme_to_new_shapes: self.apply_theme_to_new_shapes,
            editing: self.editing.clone(),
            trusted: self.data_files.trusted_files(),
        }
    }

    /// Puts back settings taken by [`Session::personal_settings`].
    pub(super) fn put_back_personal_settings(&mut self, settings: PersonalSettings) {
        let PersonalSettings { comment_author, apply_theme_to_new_shapes, editing, trusted } = settings;
        self.comment_author = comment_author;
        self.apply_theme_to_new_shapes = apply_theme_to_new_shapes;
        self.put_back_editing(editing);
        self.data_files.put_back_trusted(trusted);
    }
}
