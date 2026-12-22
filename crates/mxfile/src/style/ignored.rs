//! The names of the keys a style text has that the importer does not read, counted: at most [`MAX_IGNORED_NAMES`] apart, the rest together.

use std::collections::HashMap;

/// How many distinct ignored key names one style keeps apart: the rest are counted together. A style has a handful; a hostile one has millions, and each name kept costs memory.
pub const MAX_IGNORED_NAMES: usize = 64;

/// The longest an ignored key's name is kept, in characters: the report cuts it far shorter.
pub const MAX_IGNORED_NAME_CHARS: usize = 64;

/// The names of the keys a style text has that the importer does not read, counted: at most [`MAX_IGNORED_NAMES`] apart, the rest together.
#[derive(Default)]
pub(super) struct Ignored<'a> {
    names: HashMap<&'a str, u32>,
    pub(super) other: u32,
}

impl<'a> Ignored<'a> {
    /// Counts one use of the key `name`, cut to [`MAX_IGNORED_NAME_CHARS`] characters.
    pub(super) fn add(&mut self, name: &'a str) {
        let name = name.char_indices().nth(MAX_IGNORED_NAME_CHARS).and_then(|(i, _)| name.get(..i)).unwrap_or(name);
        if let Some(n) = self.names.get_mut(name) {
            *n = n.saturating_add(1);
        } else if self.names.len() < MAX_IGNORED_NAMES {
            self.names.insert(name, 1);
        } else {
            self.other = self.other.saturating_add(1);
        }
    }

    /// The names with their counts, by name.
    pub(super) fn into_sorted(self) -> Box<[(Box<str>, u32)]> {
        let mut names: Vec<(Box<str>, u32)> = self.names.into_iter().map(|(name, n)| (Box::from(name), n)).collect();
        names.sort();
        names.into_boxed_slice()
    }
}
