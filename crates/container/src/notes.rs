//! What a reader of another program's file did not keep as it was: classes with a count and the first cases of each.
//!
//! A reader names its classes once ([`Classes`]), in the order the person is told of them, and counts into a [`Notes`] of them. What is held is bounded whatever the file holds: the classes are
//! the reader's own, each keeps at most [`CASES_KEPT`] cases, and a case at most 60 characters.

use std::collections::BTreeMap;
use std::marker::PhantomData;

/// Most cases a class keeps.
pub const CASES_KEPT: usize = 5;

/// Most characters of one case.
const CASE_CHARS: usize = 60;

/// The classes of a reader.
pub trait Classes {
    /// Every class, in the order the person is told of them.
    const ALL: &'static [&'static str];
    /// The class of a value that is not of its attribute's type.
    const INVALID: &'static str;
}

/// One class that applied: how many times, and the first cases, each once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Noted {
    pub count: u64,
    pub cases: Vec<String>,
}

/// The classes that applied, by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notes<C> {
    kept: BTreeMap<&'static str, Noted>,
    classes: PhantomData<C>,
}

impl<C: Classes> Notes<C> {
    /// Counts `count` more of `class`, with no case.
    pub fn count(&mut self, class: &'static str, count: u64) {
        if count > 0 {
            let noted = self.kept.entry(class).or_default();
            noted.count = noted.count.saturating_add(count);
        }
    }

    /// Counts one more of `class` and keeps `case`, cut, when it is a new one and there is room.
    pub fn add(&mut self, class: &'static str, case: &str) {
        self.count(class, 1);
        let Some(noted) = self.kept.get_mut(class).filter(|noted| noted.cases.len() < CASES_KEPT) else { return };
        let case: String = case.chars().take(CASE_CHARS).collect();
        if !case.is_empty() && !noted.cases.contains(&case) {
            noted.cases.push(case);
        }
    }

    /// Counts a value that is not of its attribute's type.
    pub fn invalid(&mut self, attribute: &str, value: &str) {
        // Both are cut before they are joined: a value may be a megabyte.
        let cut = |text: &str| text.chars().take(CASE_CHARS).collect::<String>();
        self.add(C::INVALID, &format!("{}={}", cut(attribute), cut(value)));
    }

    /// What was noted of `class`.
    pub fn get(&self, class: &str) -> Option<&Noted> {
        self.kept.get(class)
    }

    /// Every class that applied, in the order of [`Classes::ALL`].
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, &Noted)> {
        C::ALL.iter().filter_map(|class| self.kept.get(class).map(|noted| (*class, noted)))
    }
}

impl<C> Default for Notes<C> {
    fn default() -> Notes<C> {
        Notes { kept: BTreeMap::new(), classes: PhantomData }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/container/src/notes/tests.rs"]
mod tests;
