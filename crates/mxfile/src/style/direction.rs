//! A side of a box: `direction` and `gradientDirection`.

/// A side of a box: `direction` and `gradientDirection`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// `east`.
    East,
    /// `south`.
    South,
    /// `west`.
    West,
    /// `north`.
    North,
}

impl Direction {
    pub(super) fn of(word: Option<&str>, default: Direction) -> Direction {
        match word {
            Some("east") => Direction::East,
            Some("south") => Direction::South,
            Some("west") => Direction::West,
            Some("north") => Direction::North,
            _ => default,
        }
    }
}
