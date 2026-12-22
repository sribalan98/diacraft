//! The English dictionaries of a window whose host fetches them (the web build carries none): each is asked for when a check or a command meets text in it, and given to
//! the engine when both of its files are here.
//!
//! Until then the engine calls the language loading, so the editor marks none of its words and says so. A file that cannot be had withdraws the English: the text is
//! then left unmarked and the editor says why.

use diacraft_engine::doc::lang::Tag;
use diacraft_engine::proof::English;
use egui::Context;

use crate::app::DiacraftApp;
use crate::host::asset_host::{Asset, DictionaryFile, EnglishDictionaries, Fetch};

/// What the window keeps of the fetching.
#[derive(Default)]
pub(crate) struct FetchedDictionaries {
    /// The Englishes that could not be had, with the words for why.
    failed: Vec<(English, String)>,
}

impl DiacraftApp {
    /// Tells the engine which Englishes the host fetches, so that each is loading until it comes: for a window just given a host, and for a session that took the place
    /// of the window's own.
    pub(crate) fn offer_fetched_dictionaries(&mut self) {
        if self.assets.english_dictionaries() != EnglishDictionaries::Fetched {
            return;
        }
        let failed = &self.ui.proof.fetched.failed;
        let offered: Vec<English> = English::ALL.into_iter().filter(|english| !failed.iter().any(|(gone, _)| gone == english)).collect();
        self.session.offer_dictionaries(&offered);
    }

    /// Before a frame: asks the host for the dictionaries the engine wants and gives the engine those that have come.
    pub(crate) fn advance_fetched_dictionaries(&mut self, ctx: &Context) {
        if self.assets.english_dictionaries() != EnglishDictionaries::Fetched {
            return;
        }
        for english in self.session.wanted_dictionaries() {
            self.fetch_english(ctx, english);
        }
    }

    fn fetch_english(&mut self, ctx: &Context, english: English) {
        let (aff, dic) = (Asset::Dictionary(english, DictionaryFile::Aff), Asset::Dictionary(english, DictionaryFile::Dic));
        let given = match (self.assets.get(ctx, aff), self.assets.get(ctx, dic)) {
            (Fetch::Failed(words), _) | (_, Fetch::Failed(words)) => Err(words),
            (Fetch::Ready(affix), Fetch::Ready(words)) => self.session.register_dictionary(english, affix.as_slice(), words.as_slice()),
            _ => return,
        };
        if let Err(words) = given {
            log::warn!("the dictionary of {} could not be had: {words}", english.tag());
            self.ui.proof.fetched.failed.push((english, words));
            self.session.withdraw_dictionary(english);
        }
        self.assets.taken(aff);
        self.assets.taken(dic);
        ctx.request_repaint();
    }

    /// The words for an English among `missing` that will not come in this run, when this is a window that fetches its Englishes.
    pub(crate) fn dictionary_note(&self, missing: &[Tag]) -> Option<String> {
        let source = self.assets.english_dictionaries();
        if source == EnglishDictionaries::InProgram {
            return None;
        }
        let english = missing.iter().filter_map(English::of).next()?;
        if source == EnglishDictionaries::Unavailable {
            return Some("English proofing is not available in this build.".to_owned());
        }
        let (_, words) = self.ui.proof.fetched.failed.iter().find(|(gone, _)| *gone == english)?;
        Some(format!("English proofing is not available: {words}."))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/fetched_dictionaries/tests.rs"]
mod tests;
