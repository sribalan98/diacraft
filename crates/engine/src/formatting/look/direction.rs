//! The reading direction of a paragraph (`Paragraph` `Flags`).

/// The reading direction of a paragraph (`Paragraph` `Flags`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    LeftToRight,
    RightToLeft,
}

impl Direction {
    /// The number `Flags` holds.
    pub fn cell(self) -> u32 {
        match self {
            Direction::LeftToRight => 0,
            Direction::RightToLeft => 1,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Direction::LeftToRight => "ltr",
            Direction::RightToLeft => "rtl",
        }
    }

    pub fn from_word(word: &str) -> Option<Direction> {
        [Direction::LeftToRight, Direction::RightToLeft].into_iter().find(|d| d.word().eq_ignore_ascii_case(word))
    }

    /// From the number `Flags` holds: 1 is right to left, and anything else reads left to right.
    #[expect(clippy::cast_possible_truncation, reason = "a direction cell is rounded to a whole number")]
    pub fn from_cell(n: f64) -> Direction {
        if n.round() as i64 == 1 { Direction::RightToLeft } else { Direction::LeftToRight }
    }
}
