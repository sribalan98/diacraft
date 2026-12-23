//! The dictionaries a person adds where the program keeps no folder for them (the browser): each pair is given to the checker as bytes and
//! lasts as long as the page.
//!
//! The pair is judged as one written into the person's folder is (`install::named`): the same name, the same language, the same caps. Its bytes count against the
//! checker's memory budget, which refuses what does not fit in words. Only a pair added this way is ever removed this way.

use diacraft_doc::lang::Tag;
use diacraft_proof::English;
use diacraft_proof::sources::Pair;

use super::install::{Installed, named};
use super::state::Proofing;
use crate::draw::Problem;

/// The most languages one visit adds a dictionary for: the checker keeps fewer pairs than this at once.
const MOST_ADDED: usize = 256;

/// Whether the dictionaries a person adds last a visit, and the languages they were added for.
#[derive(Debug)]
pub(super) struct Visit {
    on: bool,
    added: Vec<Tag>,
}

impl Proofing {
    /// Whether a dictionary the person adds is given to the checker as bytes and lasts as long as the page, in place of a file in a folder.
    pub(crate) fn dictionaries_last_a_visit(&self) -> bool {
        self.visit.on
    }

    /// Whether the dictionary of `asked` is one the person added in this visit.
    pub(crate) fn is_added_for_the_visit(&self, asked: &Tag) -> bool {
        self.visit.added.iter().any(|added| serves(added, asked))
    }

    /// Gives the checker each pair as bytes, in the language its name or `language` says. A pair for a language that has one takes its place; every text is checked again.
    pub(crate) fn add_for_the_visit(&mut self, pairs: &[Pair], language: Option<&Tag>) -> Result<Vec<Installed>, Problem> {
        let named = named(pairs, language)?;
        let mut done = Vec::with_capacity(named.len());
        let mut refused = None;
        for (name, tag, pair) in named {
            if !self.visit.added.contains(&tag) && self.visit.added.len() >= MOST_ADDED {
                refused = Some(format!("dictionaries for more than {MOST_ADDED} languages were added already"));
                break;
            }
            if let Err(error) = self.sources.register(&tag, &pair.aff, &pair.dic) {
                refused = Some(error.to_string());
                break;
            }
            if !self.visit.added.contains(&tag) {
                self.visit.added.push(tag.clone());
            }
            done.push(Installed { name, language: Some(tag) });
        }
        if !done.is_empty() {
            self.reread_dictionaries();
        }
        match refused {
            None => Ok(done),
            Some(why) if done.is_empty() => Err(Problem::failed(why)),
            Some(why) => Err(Problem::failed(format!("{why} ({} of the dictionaries were added before it)", done.len()))),
        }
    }

    /// Takes out the pair added for `tag` in this visit. How many went: none for a language no dictionary was added for.
    pub(crate) fn remove_from_the_visit(&mut self, tag: &Tag) -> usize {
        if !self.visit.added.contains(tag) {
            return 0;
        }
        self.visit.added.retain(|added| added != tag);
        let removed = self.sources.unregister(tag);
        if removed {
            self.reread_dictionaries();
        }
        usize::from(removed)
    }
}

impl Default for Visit {
    fn default() -> Visit {
        Visit { on: the_program_has_no_folder(), added: Vec::new() }
    }
}

/// Whether the program is the browser's, which keeps no folder of the person's dictionaries.
fn the_program_has_no_folder() -> bool {
    cfg!(target_arch = "wasm32")
}

/// The part of a language tag that names the language: `de` of `de-AT`.
fn primary(tag: &Tag) -> &str {
    tag.as_str().split('-').next().unwrap_or_default()
}

/// Whether a pair added for `added` is the one that serves `asked`: an English serves itself (`en-GB` serves `en-NZ`), another language serves its regions.
fn serves(added: &Tag, asked: &Tag) -> bool {
    match (English::of(added), English::of(asked)) {
        (Some(one), Some(other)) => one == other,
        (None, None) => primary(added).eq_ignore_ascii_case(primary(asked)),
        _ => false,
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/engine/src/language/proof/visit/seams.rs"]
mod seams;
