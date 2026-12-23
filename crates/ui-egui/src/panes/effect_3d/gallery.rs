//! A gallery: its tiles by group, each `(the word the command takes, the name)`.

use super::Art;

/// A gallery: its tiles by group, each `(the word the command takes, the name)`.
pub(super) struct Gallery {
    pub(super) art: Art,
    pub(super) groups: &'static [(&'static str, &'static [(&'static str, &'static str)])],
    /// The number of a word.
    pub(super) number: fn(&str) -> Option<u8>,
    /// What the button says for a 0 that no tile stands for.
    pub(super) zero: &'static str,
}

impl Gallery {
    /// What the button says of the number `n`: the tile's name, the word for none, or **Custom** for a number with no tile.
    pub(super) fn name_of(&self, n: u8) -> &'static str {
        let tile = self.groups.iter().flat_map(|(_, tiles)| tiles.iter()).find(|(word, _)| (self.number)(word) == Some(n));
        match tile {
            Some((_, name)) => name,
            None if n == 0 => self.zero,
            None => "Custom",
        }
    }
}
