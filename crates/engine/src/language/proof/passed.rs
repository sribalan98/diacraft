//! The places Ignore passed over: a word of a shape, with the text round it, that the check does not stop at again while the drawing is open.
//!
//! A place is the shape (its page, its `ID` and which shape of that `ID` it is), the word as the dictionaries key it, and the characters of the paragraph just before and
//! after it. Text typed far from the word leaves the place passed; text typed next to it, or a change of the word, makes it a finding again. The places are the
//! session's: they are never saved, and another drawing made or opened clears them. A place is of one document: a master's window holds a shape 1 of its own.

use std::collections::HashSet;

use diacraft_proof::dicts::word_key;

/// The most places one drawing passes over.
pub(crate) const MAX_PASSED: usize = 10_000;
/// The characters of the paragraph kept before the word and after it.
const AROUND: usize = 24;

/// A shape of a page: its page, its `ID`, and how many shapes of the same `ID` come before it on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Place {
    pub page: u32,
    pub id: u32,
    pub nth: u32,
}

/// A word of a shape of a document with the text round it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Passed {
    document: String,
    place: Place,
    word: String,
    before: String,
    after: String,
}

/// More places than a drawing may pass over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Full;

/// What Ignore has passed over in the open drawing.
#[derive(Default)]
pub(crate) struct PassedPlaces {
    /// The document whose places are passed over and asked about ([`PassedPlaces::of_document`]).
    document: String,
    set: HashSet<Passed>,
}

impl PassedPlaces {
    /// Makes the places passed over from now, and asked about, those of the document `document`.
    pub(crate) fn of_document(&mut self, document: String) {
        self.document = document;
    }

    pub(crate) fn clear(&mut self) {
        self.set.clear();
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.set.is_empty()
    }

    pub(crate) fn len(&self) -> usize {
        self.set.len()
    }

    /// Passes over the characters `start..end` of the paragraph whose characters are `chars`, of the shape at `place`. Whether the place is new.
    pub(crate) fn pass(&mut self, place: Place, chars: &[char], start: usize, end: usize) -> Result<bool, Full> {
        let Some(key) = key_of(&self.document, place, chars, start, end) else { return Ok(false) };
        if !self.set.contains(&key) && self.set.len() >= MAX_PASSED {
            return Err(Full);
        }
        Ok(self.set.insert(key))
    }

    /// Whether Ignore passed over the characters `start..end` of the paragraph whose characters are `chars`, of the shape at `place`.
    pub(crate) fn passes(&self, place: Place, chars: &[char], start: usize, end: usize) -> bool {
        !self.set.is_empty() && key_of(&self.document, place, chars, start, end).is_some_and(|key| self.set.contains(&key))
    }
}

/// The place of the characters `start..end` of a paragraph of `document` whose characters are `chars`, or `None` when they lie outside it.
fn key_of(document: &str, place: Place, chars: &[char], start: usize, end: usize) -> Option<Passed> {
    let word = chars.get(start..end)?;
    let before = chars.get(start.saturating_sub(AROUND)..start)?;
    let after = chars.get(end..end.saturating_add(AROUND).min(chars.len()))?;
    let word = word_key(&word.iter().collect::<String>());
    Some(Passed { document: document.to_owned(), place, word, before: before.iter().collect(), after: after.iter().collect() })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/language/proof/passed/tests.rs"]
mod tests;
