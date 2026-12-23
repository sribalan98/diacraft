//! The session a file was read into takes the place of the window's: what is the person's and not the drawing's goes over to it.

use std::sync::Arc;

use diacraft_engine::Session;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Puts `session`, which a file was read into and which has the stencils open for editing already, in the place of the window's. Apply Theme to New Shapes, the editing
    /// languages, the proofing settings, the files of My Shapes and the data files said to be read go over to it.
    pub(super) fn replace_session(&mut self, mut session: Session) {
        self.keep_session_settings();
        session.carry_trusted_files_from(&self.session);
        let apply_theme = self.session.apply_theme_to_new_shapes();
        let editing: Vec<String> = self.session.editing_languages().iter().map(|tag| tag.as_str().to_owned()).collect();
        self.session = session;
        if let Some(store) = &self.my_shapes {
            self.session.set_my_shapes_store(Arc::clone(store));
        }
        self.session.set_apply_theme_to_new_shapes(apply_theme);
        self.session.set_editing_languages(&editing);
        self.give_proofing_settings();
        self.offer_fetched_dictionaries();
        self.stencils_after_open();
    }
}
