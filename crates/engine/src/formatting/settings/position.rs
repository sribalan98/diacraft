//! Where a run sits against the baseline: the Font tab's Position (`Pos`).

/// Where a run sits against the baseline: the Font tab's Position (`Pos`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Normal,
    Superscript,
    Subscript,
}

impl Position {
    pub fn from_word(word: &str) -> Option<Position> {
        match word.trim().to_ascii_lowercase().as_str() {
            "normal" => Some(Position::Normal),
            "superscript" => Some(Position::Superscript),
            "subscript" => Some(Position::Subscript),
            _ => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Position::Normal => "normal",
            Position::Superscript => "superscript",
            Position::Subscript => "subscript",
        }
    }

    /// The number `Pos` holds.
    pub fn cell(self) -> u32 {
        match self {
            Position::Normal => 0,
            Position::Superscript => 1,
            Position::Subscript => 2,
        }
    }

    /// What a `Pos` holds: 1 raised, 2 lowered, anything else as it is.
    #[expect(clippy::cast_possible_truncation, reason = "a position cell is rounded to a whole number")]
    pub fn from_cell(n: f64) -> Position {
        match n.round() as i64 {
            1 => Position::Superscript,
            2 => Position::Subscript,
            _ => Position::Normal,
        }
    }
}
