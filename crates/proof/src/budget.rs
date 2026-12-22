//! The limits of one check and one answer of suggestions.

/// The most characters of a word that is checked. A longer one is left alone.
pub use diacraft_prefs::words::MAX_WORD_CHARS;

/// The most characters of one paragraph that are checked. The rest of a longer one is not read, and the answer says so.
pub const MAX_TEXT_CHARS_CHECKED: usize = 1_000_000;

/// The most bytes of one piece of a paragraph given to craft-proof. A longer paragraph is cut at white space, so a repeated word across a cut is not found.
pub const MAX_PIECE_BYTES: usize = 65_536;

/// The most suggestions for one word.
pub const MAX_SUGGESTIONS: usize = 20;

/// The suggestions a menu shows.
pub const MENU_SUGGESTIONS: usize = 5;

/// The most languages checked in one drawing.
pub const MAX_DOC_LANGUAGES: usize = 64;
