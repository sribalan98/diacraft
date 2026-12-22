//! The names the pages of a drawing, or the layers of a page, have been given: each is taken once.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{MAX_NAME_CHARS, page_name_key};

use crate::error::DrawioError;
use crate::report::{Reading, Unit};

/// The widest number a candidate holds: `u64` goes to 20 digits, and 10^19 names are beyond any file.
const MAX_DIGITS: u32 = 19;

/// The names the pages of a drawing, or the layers of a page, have been given: each is taken once. **Page names are taken without regard to case** ([`Names::of_pages`]): no two pages
/// of a drawing have one name, as the engine's own commands hold them (`page_name_key`).
#[derive(Default)]
pub(crate) struct Names {
    /// The keys of the names taken ([`Names::key`]).
    taken: HashSet<String>,
    /// Whether names differing only in case are one name.
    any_case: bool,
    /// The next number to try after a prefix, **kept for each prefix that forms a candidate and not for each name that was asked for** (the security finding): two
    /// names that differ only past the cut make the same candidates, and a memo of each would make each new one walk again the numbers the others had used, which is quadratic in
    /// the names. Each string `prefix (n)` is tried at most once, whoever asks, so the tries are the names asked for and the names the file already holds that they step over.
    next: HashMap<String, u64>,
}

impl Names {
    /// `base`, or `base (2)`, `base (3)` and so on until the name is not taken, the base cut so that the whole is within the model's 255 characters. Each name tried is
    /// charged to the read's work before it is looked up ([`Unit::NameTries`]).
    ///
    /// The cut depends on how many digits the number has (`base (9)` and `base (10)` leave room for one character less), so the counters are kept for each prefix and a number's width
    /// goes up only when the one before it is spent; a base short enough to be cut at no width has one counter for all of them.
    pub(crate) fn unique(&mut self, base: String, reading: &mut Reading<'_>) -> Result<String, DrawioError> {
        reading.charge(Unit::NameTries, 1)?;
        if self.take(&base) {
            return Ok(base);
        }
        let mut low = 2u64;
        for width in 1..=MAX_DIGITS {
            let Some(high) = 10u64.checked_pow(width) else { break };
            let room = MAX_NAME_CHARS.saturating_sub(width as usize + 3);
            let prefix: String = base.chars().take(room).collect();
            // The counter is the key's, so that two names that differ only in case do not walk the numbers of one another again.
            let counted = self.key(&prefix);
            let mut n = self.next.get(&counted).copied().unwrap_or(low).max(low);
            while n < high {
                reading.charge(Unit::NameTries, 1)?;
                let candidate = format!("{prefix} ({n})");
                n += 1;
                if self.take(&candidate) {
                    self.next.insert(counted, n);
                    return Ok(candidate);
                }
            }
            // The numbers of this width are spent (`n` is at `high`, or past it when this prefix is already further on): keep the further of the two.
            self.next.insert(counted, n);
            low = high;
        }
        Err(DrawioError::too_complex("There are more names alike than DiaCraft gives a page or a layer."))
    }

    /// The names of a drawing's pages, none taken yet: two that differ only in case are one name.
    pub(crate) fn of_pages() -> Names {
        Names { any_case: true, ..Names::default() }
    }

    /// A set of names that holds each of `reserved` already: the layers of a page are named in one of these, with the names an OpenDocument drawing reserves taken.
    pub(in crate::model) fn with_taken(reserved: &[&str]) -> Names {
        Names { taken: reserved.iter().map(|n| (*n).to_owned()).collect(), ..Names::default() }
    }

    /// What `name` is compared by.
    fn key(&self, name: &str) -> String {
        if self.any_case { page_name_key(name) } else { name.to_owned() }
    }

    /// Takes `name` when no name of its key is taken. → whether it was free.
    fn take(&mut self, name: &str) -> bool {
        let key = self.key(name);
        self.taken.insert(key)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/drawing/pages/names/tests.rs"]
mod tests;
