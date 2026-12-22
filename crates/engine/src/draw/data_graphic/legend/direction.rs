//! Which way the field containers of a legend lie.

/// Which way the field containers of a legend lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Side by side.
    Horizontal,
    /// One under the next.
    Vertical,
}

impl Direction {
    pub fn word(self) -> &'static str {
        match self {
            Direction::Horizontal => "horizontal",
            Direction::Vertical => "vertical",
        }
    }

    pub fn parse(word: &str) -> Option<Direction> {
        [Direction::Horizontal, Direction::Vertical].into_iter().find(|d| d.word() == word)
    }

    /// What `User.msvSDListDirection` of the outer list holds: 0 lays its members left to right, 2 top to bottom.
    pub(super) fn list_direction(self) -> &'static str {
        match self {
            Direction::Horizontal => "0",
            Direction::Vertical => "2",
        }
    }
}
