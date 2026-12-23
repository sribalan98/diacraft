//! The four Englishes craft-proof keeps a dictionary slot for, and which of them a language tag reads.
//!
//! A build that carries no English (the browser) is given the dictionary of each one a drawing uses ([`crate::sources::Sources::register`]).

use craft_proof::ProofLang;
use diacraft_doc::lang::Tag;

/// An English with a dictionary of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum English {
    UnitedStates,
    Britain,
    Canada,
    Australia,
}

impl English {
    /// Every English.
    pub const ALL: [English; 4] = [English::UnitedStates, English::Britain, English::Canada, English::Australia];

    /// The English `tag` is checked in: `en` reads American, `en-NZ` British. `None` for a language that is not English.
    pub fn of(tag: &Tag) -> Option<English> {
        match ProofLang::from_tag(Some(tag.as_str())) {
            ProofLang::En => Some(English::UnitedStates),
            ProofLang::EnGb => Some(English::Britain),
            ProofLang::EnCa => Some(English::Canada),
            ProofLang::EnAu => Some(English::Australia),
            _ => None,
        }
    }

    /// The tag its dictionary is registered under.
    pub const fn tag(self) -> &'static str {
        match self {
            English::UnitedStates => "en-US",
            English::Britain => "en-GB",
            English::Canada => "en-CA",
            English::Australia => "en-AU",
        }
    }

    /// Whether a dictionary of this English has been given to craft-proof as bytes.
    pub fn is_registered(self) -> bool {
        craft_proof::registered_dictionaries().iter().any(|held| held.eq_ignore_ascii_case(self.tag()))
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/proof/src/english/tests.rs"]
mod tests;
