//! The window's settings: its type of `config.toml`, and how the window holds, saves and tells of the profile.
//!
//! `docs/architecture.md`, "The person's settings", gives the store. The window holds a `Profile<WindowPrefs>` behind the engine's
//! [`Profile`]: on the desktop craft-settings keeps `config.toml` in the platform's config folder, in the browser the same text is a
//! `localStorage` key behind a [`PrefsHost`] (`apps/diacraft-web/src/prefs/web.rs`), and in a test it is in memory (`Profile::in_memory`);
//! the rest of the window is the same code on all three. A program that drives the window changes the same settings through the engine's
//! commands and the profile's `update`, each change named. [`WindowPrefs`] holds the engine's sections (`[proofing]`, `[autocorrect]`,
//! `[language]`) and the window's own, the fields of [`InterfacePrefs`] (`[interface]`) and of the sections beside it.

mod interface_prefs;
mod window_prefs;

pub use diacraft_engine::prefs::{
    Change, Edit, FileHost, FileKind, FileName, LocaleSource, MemoryHost, PrefsError, PrefsHost, Profile, ProfileChange, Report, Tick, changes_json,
};
pub use interface_prefs::InterfacePrefs;
pub use window_prefs::WindowPrefs;

use diacraft_engine::doc::lang;
use diacraft_engine::proof::{ProofingSetup, installed_packs_dir};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use interface_prefs::{DEFAULT_RECOVERY_MINUTES, MOST_RECOVERY_MINUTES};
use serde_json::json;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Gives the window its settings: it saves what changed after a quiet period (the engine's `tick`, once a frame, which also asks for the frame
    /// that saves an idle window), and when it closes. The program that opens the profile tells the person what its [`Report`] says
    /// (`with_notice`), once. The session works by the settings it holds a copy of (Apply Theme to New Shapes).
    #[must_use]
    pub fn with_prefs(mut self, profile: Profile<WindowPrefs>) -> DiacraftApp {
        self.session.set_apply_theme_to_new_shapes(profile.get().engine.themes.apply_to_new_shapes);
        self.session.set_editing_languages(&profile.session_languages());
        self.session.set_proofing(proofing_setup(&profile));
        self.start_drawing_in_preferred_language();
        self.ui.data.recent = crate::features::data::file::Recent::from_stored(&profile.get().interface.data_files);
        self.prefs = Some(profile);
        self.resolve_language();
        self
    }

    /// Makes the start drawing over in the person's preferred language: the window opens on a new drawing made before its settings were read, so one that is still as it was made, and
    /// in another language than the person's, is made again as New makes it.
    fn start_drawing_in_preferred_language(&mut self) {
        let Some(preferred) = self.session.preferred_language() else { return };
        let only_the_start = matches!(self.session.journal(), [(command, params)] if command == "file.new" && params.as_object().is_some_and(serde_json::Map::is_empty));
        let untouched = only_the_start && !self.session.is_dirty();
        let differs = self.session.document().is_some_and(|doc| lang::document_language(doc, None) != *preferred);
        if untouched
            && differs
            && let Err(e) = self.session.execute("file.new", &json!({}))
        {
            log::warn!("could not start the new drawing in the preferred language: {e}");
        }
    }

    /// The window's settings, when it has them.
    pub fn prefs(&self) -> Option<&Profile<WindowPrefs>> {
        self.prefs.as_ref()
    }

    /// The window's settings, to change. A change is named by what [`Profile::update`] returns.
    pub fn prefs_mut(&mut self) -> Option<&mut Profile<WindowPrefs>> {
        self.prefs.as_mut()
    }

    /// Whether the title bar's search box is collapsed to a magnifier (`InterfacePrefs::collapse_search`).
    pub(crate) fn search_collapsed(&self) -> bool {
        self.prefs().map_or(self.ui.collapse_search, |profile| profile.get().interface.collapse_search)
    }

    /// Collapses the search box to a magnifier or shows it whole, and keeps the choice with the person's settings.
    pub fn set_search_collapsed(&mut self, collapsed: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.collapse_search = collapsed);
            }
            None => self.ui.collapse_search = collapsed,
        }
    }

    /// Whether Run in developer mode is on (`InterfacePrefs::developer_mode`): the person's setting, or this window's own for a window with no settings. A dialog that has a
    /// developer's part asks this.
    pub fn developer_mode(&self) -> bool {
        self.prefs().map_or(self.ui.developer_mode, |profile| profile.get().interface.developer_mode)
    }

    /// Turns Run in developer mode on or off, and keeps the choice with the person's settings.
    pub(crate) fn set_developer_mode(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.developer_mode = on);
            }
            None => self.ui.developer_mode = on,
        }
    }

    /// Gives a session that took the place of the window's own (a file was opened) the person's proofing settings, which it holds a copy of: their options, their words
    /// and their dictionary folders.
    pub(crate) fn give_proofing_settings(&mut self) {
        if let Some(profile) = self.prefs.as_ref() {
            self.session.set_proofing(proofing_setup(profile));
        }
    }

    /// Puts into the profile what a command changed of the settings the session holds a copy of (`theme.apply_to_new_shapes`, `language.editing` and the proofing settings), so that it
    /// is saved, and returns what could not be saved, in words.
    fn save_session_settings(&mut self) -> Vec<String> {
        let mut failed = Vec::new();
        for change in self.session.take_profile_changes() {
            if let Some(profile) = self.prefs.as_mut()
                && let Err(e) = profile.save_change(&change)
            {
                log::warn!("a change of the proofing settings was not saved: {e}");
                failed.push(format!("DiaCraft could not save its settings: {e}"));
            }
        }
        let on = self.session.apply_theme_to_new_shapes();
        if let Some(profile) = self.prefs.as_mut()
            && profile.get().engine.themes.apply_to_new_shapes != on
        {
            profile.update(|p| p.engine.themes.apply_to_new_shapes = on);
        }
        if let Some(languages) = self.session.take_editing_change() {
            // The bar names a drawing with no language by the preferred one.
            self.ui.status_language = None;
            if let Some(profile) = self.prefs.as_mut() {
                profile.update(|p| p.engine.language.editing = languages);
            }
        }
        failed
    }

    /// Puts into the profile what a command changed of the settings the session holds a copy of (`theme.apply_to_new_shapes`, `language.editing` and the proofing settings), so that it
    /// is saved, and tells the person what could not be saved.
    pub(crate) fn keep_session_settings(&mut self) {
        let failed = self.save_session_settings();
        if !failed.is_empty() {
            self.set_notice(&failed.join("; "));
        }
    }

    /// Keeps the files the Data Selector and Quick Import offer again with the person's settings (`InterfacePrefs::data_files`), so that the next run offers them. The browser keeps them for
    /// its run only and writes none.
    pub(crate) fn keep_data_files(&mut self) {
        if self.has_file_host() {
            return;
        }
        let files = self.ui.data.recent.paths().to_vec();
        if let Some(profile) = self.prefs.as_mut()
            && profile.get().interface.data_files != files
        {
            profile.update(|prefs| prefs.interface.data_files = files);
        }
    }

    /// Saves what has waited out its quiet period, asks for the frame that saves what is still waiting, and tells the person what the profile has to say: a file that was
    /// broken while the window ran and moved aside, a save that failed (once).
    pub(crate) fn advance_prefs(&mut self, ctx: &egui::Context) {
        let mut notes = self.save_session_settings();
        // The list of recent drawings: written at most once a second, and at once after Remove from list. Its words name no path of the list.
        let recent = self.recent.tick();
        if let Some(wait) = recent.next_in {
            ctx.request_repaint_after(wait);
        }
        notes.extend(self.recent.take_notes());
        if let Some(failed) = recent.failed {
            notes.push(format!("DiaCraft could not save its list of recent drawings: {failed}"));
        }
        if let Some(profile) = self.prefs.as_mut() {
            let tick = profile.tick();
            if let Some(wait) = tick.next_in {
                ctx.request_repaint_after(wait);
            }
            notes.extend(profile.take_notes());
            if let Some(failed) = tick.failed {
                notes.push(format!("DiaCraft could not save its settings: {failed}"));
            }
        }
        if !notes.is_empty() {
            self.set_notice(&notes.join("; "));
        }
    }

    /// Saves the settings now, as the window closes. A profile that is read-only was told of when it opened and is not told of again.
    pub(crate) fn flush_prefs(&mut self) {
        self.keep_session_settings();
        if let Err(e) = self.recent.flush() {
            log::warn!("the list of recent drawings was not saved when the window closed: {e}");
        }
        if let Some(profile) = self.prefs.as_mut()
            && let Err(e) = profile.flush()
        {
            log::warn!("the settings were not saved when the window closed: {e}");
        }
    }
}

/// The proofing settings of `profile`, with the folder of the dictionaries the person adds where there is one, and the packs that ship with the program.
fn proofing_setup(profile: &Profile<WindowPrefs>) -> ProofingSetup {
    let mut setup = ProofingSetup::from_profile(profile);
    #[cfg(not(target_arch = "wasm32"))]
    {
        setup.person_dictionaries = profile.is_persistent().then(diacraft_engine::prefs::dictionaries_dir_from_env).flatten();
    }
    setup.shipped_dictionaries = installed_packs_dir();
    setup
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/prefs_host/tests.rs"]
mod tests;
