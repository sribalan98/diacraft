//! What separates the fields of a record.

/// What separates the fields of a record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Separator {
    /// `,`, the default.
    #[default]
    Comma,
    /// `;`, which a spreadsheet whose decimal separator is a comma reads.
    Semicolon,
    /// A tab.
    Tab,
}

impl Separator {
    /// The three, in the order a list shows them.
    pub const ALL: [Separator; 3] = [Separator::Comma, Separator::Semicolon, Separator::Tab];

    /// The character that is written between two fields.
    pub fn character(self) -> char {
        match self {
            Separator::Comma => ',',
            Separator::Semicolon => ';',
            Separator::Tab => '\t',
        }
    }

    /// The word a command or a list names it by: `comma`, `semicolon` or `tab`.
    pub fn word(self) -> &'static str {
        match self {
            Separator::Comma => "comma",
            Separator::Semicolon => "semicolon",
            Separator::Tab => "tab",
        }
    }

    /// The separator `word` names, in any letter case; `None` for any other word.
    pub fn from_word(word: &str) -> Option<Separator> {
        Separator::ALL.into_iter().find(|s| s.word().eq_ignore_ascii_case(word.trim()))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/data/src/csv_write/separator/tests.rs"]
mod tests;
