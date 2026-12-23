//! The session's side of the spelling check: the person's settings a host gives it, the changes it has to save, and the state the check works with.

use diacraft_doc::lang::{self, Tag};
use diacraft_doc::{Document, Owner};
use diacraft_prefs::ProfileChange;

use super::Session;
use crate::proof::{Counts, DictionaryLoad, EditorCheck, English, Place, ProfileSink, Proofing, ProofingSetup, Reading, read_shape_text};

impl Session {
    /// Gives the session the person's proofing settings: the options, the word lists and the dictionary folders. A host calls it when it opens the profile and again when the
    /// person changes a proofing setting outside a command. No drawing is changed.
    pub fn set_proofing(&mut self, setup: ProofingSetup) {
        self.proofing_mut().set_up(setup);
    }

    /// The words to mark in the text of shape `id` of page `page` of `doc`, which is the drawing as it will be once what an editor holds is sent: none when Check spelling
    /// as you type is off or Hide spelling errors is on, for a shape that is not checked (`NoProofing`, hidden text, every layer hidden) and for a shape that is not
    /// there. Of the text not checked before, about `budget` bytes are read ([`EditorCheck::more`]). `load` says whether a dictionary that is not ready is read now or
    /// on a thread of its own, the words of its language left alone meanwhile.
    pub fn check_editor_text(&mut self, doc: &Document, page: u32, id: u32, budget: usize, load: DictionaryLoad) -> EditorCheck {
        let preferred = self.preferred_language().cloned();
        let proofing = self.proofing_mut();
        let options = proofing.options();
        if !options.check_as_you_type || options.hide_errors {
            return EditorCheck::default();
        }
        let Some(at) = doc.find_shape(Owner::Page(page), id) else { return EditorCheck::default() };
        let mut reading = Reading::new(doc);
        if reading.standing(page, &at).is_none() {
            return EditorCheck::default();
        }
        let language = lang::document_language(doc, preferred.as_ref());
        let text = read_shape_text(&reading.res, &at, &language).at(Place { page, id, nth: 0 });
        proofing.check_editor(&text, budget, load)
    }

    /// The Englishes a host fetches as a drawing uses them (the web build, which carries none): each one is loading until [`Session::register_dictionary`] gives it.
    pub fn offer_dictionaries(&mut self, englishes: &[English]) {
        self.proofing_mut().sources().offer(englishes);
    }

    /// The host cannot give `english` after all: it is read as the program has it.
    pub fn withdraw_dictionary(&mut self, english: English) {
        self.proofing_mut().sources().withdraw(english);
    }

    /// The offered Englishes a check or a command has asked about and that are not registered yet: what the host fetches.
    pub fn wanted_dictionaries(&self) -> Vec<English> {
        self.proofing.as_ref().map_or_else(Vec::new, |proofing| proofing.sources().wanted())
    }

    /// Gives the check the Hunspell pair of `english` as bytes; every text is checked again.
    ///
    /// # Errors
    ///
    /// The words for why the pair was not taken.
    pub fn register_dictionary(&mut self, english: English, aff: &[u8], dic: &[u8]) -> Result<(), String> {
        let tag = lang::parse(english.tag()).map_err(|e| e.to_string())?;
        self.proofing_mut().sources().register(&tag, aff, dic).map_err(|e| e.to_string())
    }

    /// Ignore, for an open editor: the check passes over the word at the characters `start..end` of the text of shape `id` of page `page` of `doc` (the drawing as it will be
    /// once what the editor holds is sent) for as long as the drawing is open, and [`Session::check_editor_text`] leaves it out. Nothing is saved or written into the drawing.
    /// Whether the place is new; `Err` says in words why a word cannot be passed over.
    pub fn pass_over_in_editor_text(&mut self, doc: &Document, page: u32, id: u32, start: usize, end: usize, word: &str) -> Result<bool, String> {
        let preferred = self.preferred_language().cloned();
        let language = lang::document_language(doc, preferred.as_ref());
        let place = Place { page, id, nth: 0 };
        self.proofing_mut()
            .pass_over_in(doc, &language, place, start, end, word)
            .map_err(|problem| problem.into_engine("spelling.ignore").to_string())
    }

    /// Calls `wake` from the thread that loads a dictionary when it is ready or refused, so that an editor that found it loading can check again.
    pub fn set_dictionary_wake(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        self.proofing_mut().sources().set_wake(wake);
    }

    /// Tells the host of each change of the settings as a command makes it, so that it saves it at once. Without one, the changes wait in the session ([`Session::take_profile_changes`]).
    pub fn set_profile_sink(&mut self, sink: ProfileSink) {
        self.proofing_mut().set_sink(sink);
    }

    /// The changes of the settings that wait to be saved, in the order made: a host saves them with `Profile::save_change`.
    pub fn take_profile_changes(&mut self) -> Vec<ProfileChange> {
        self.proofing.as_mut().map_or_else(Vec::new, |proofing| proofing.take_changes())
    }

    /// What the checks of this session have done.
    pub fn proofing_counts(&self) -> Counts {
        self.proofing.as_ref().map_or_else(Counts::default, |proofing| proofing.counts())
    }

    /// What the places Ignore passes over are kept under: the active document, and for a master window the master of its owner, which a window opened again is of too.
    fn proofing_document(&self) -> String {
        let active = self.active_document();
        match self.side_info(active).map(|info| (info.owner, info.master)) {
            Some((Some(owner), Some(master))) => format!("{owner}, master {master}"),
            _ => active.to_string(),
        }
    }

    /// The spelling check's state, made on first use, for the drawing that is open now (a new or opened one starts Ignore All again).
    pub(crate) fn proofing_mut(&mut self) -> &mut Proofing {
        let (drawing, document) = (self.documents, self.proofing_document());
        let proofing = self.proofing.get_or_insert_with(Box::default);
        proofing.of_drawing(drawing);
        proofing.of_document(document);
        proofing
    }

    /// The open drawing and the check's state together, with the language a run with none of its own is in. `None` with no drawing open.
    pub(crate) fn with_proofing<T>(&mut self, run: impl FnOnce(&Document, &Tag, &mut Proofing) -> T) -> Option<T> {
        let (drawing, document) = (self.documents, self.proofing_document());
        let preferred = self.preferred_language().cloned();
        let doc = &self.state.as_ref()?.doc;
        let language = lang::document_language(doc, preferred.as_ref());
        let proofing = self.proofing.get_or_insert_with(Box::default);
        proofing.of_drawing(drawing);
        proofing.of_document(document);
        Some(run(doc, &language, proofing))
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/engine/src/session/proofing/seams.rs"]
mod seams;
