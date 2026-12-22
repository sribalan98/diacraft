//! A side of the page, for the compact tree.

/// A side of the page, for the compact tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Up,
    Down,
    Left,
    Right,
}

impl Side {
    /// Whether the side is up or down.
    pub fn is_vertical(self) -> bool {
        matches!(self, Side::Up | Side::Down)
    }
}
