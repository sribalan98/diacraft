//! *Move other shapes away on drop*: what `ShapePlowCode` says.

use crate::draw::obstacle::flags_of;

/// *Move other shapes away on drop*: what `ShapePlowCode` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plow {
    /// 0: as the page says.
    AsPage,
    /// 1: plow no shapes.
    Never,
    /// 2: plow every shape.
    Always,
}

impl Plow {
    pub const ALL: [Plow; 3] = [Plow::AsPage, Plow::Never, Plow::Always];

    /// The `ShapePlowCode` that says it.
    pub const fn code(self) -> u8 {
        match self {
            Plow::AsPage => 0,
            Plow::Never => 1,
            Plow::Always => 2,
        }
    }

    pub const fn word(self) -> &'static str {
        match self {
            Plow::AsPage => "as_page",
            Plow::Never => "never",
            Plow::Always => "always",
        }
    }

    /// The choice a word names (`as_page`, `never` or `always`, in any case, with `-` or a space for `_`).
    pub fn from_word(word: &str) -> Option<Plow> {
        let word = word.trim().to_ascii_lowercase().replace(['-', ' '], "_");
        Plow::ALL.into_iter().find(|p| p.word() == word)
    }

    /// The choice a `ShapePlowCode` says: 1 and 2 are theirs, and every other number reads as the page's.
    pub fn from_code(code: f64) -> Plow {
        match flags_of(code) {
            1 => Plow::Never,
            2 => Plow::Always,
            _ => Plow::AsPage,
        }
    }
}
