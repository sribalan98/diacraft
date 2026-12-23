//! What a session holds for the spelling check: the person's options and word lists, the dictionary sources, the drawing's Ignore All list, the kept findings and the
//! changes of the settings that wait to be saved.
//!
//! **The host gives the person's settings** ([`ProofingSetup`], made from a profile) and saves what the commands change: it gives a [`ProfileSink`] to be told of each
//! change at once, or takes the waiting changes ([`Proofing::take_changes`]). A session that is given nothing checks with the options all at their defaults, no words of the
//! person's, and keeps what a command changes for its own run.

mod proofing;
mod proofing_setup;

pub use proofing::{Counts, ProfileSink, Proofing};

pub use proofing_setup::ProofingSetup;

use diacraft_proof::Unchecked;

/// The most languages an answer names as not checked.
const MAX_UNCHECKED: usize = 2 * diacraft_proof::MAX_DOC_LANGUAGES;

/// What a walk found on its way that is not a finding.
#[derive(Clone, Debug, Default)]
pub(crate) struct Notes {
    pub unchecked: Vec<Unchecked>,
    /// A text was longer than is checked.
    pub cut: bool,
}

impl Notes {
    fn unchecked(&mut self, found: Vec<Unchecked>) {
        for each in found {
            if self.unchecked.len() < MAX_UNCHECKED && !self.unchecked.iter().any(|kept| kept.language == each.language) {
                self.unchecked.push(each);
            }
        }
    }
}
