//! A place: a horizontal and a vertical value.

use super::{Horizontal, Vertical};

/// A place: a horizontal and a vertical value. The default of a definition is Far Right and Middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub horizontal: Horizontal,
    pub vertical: Vertical,
}

impl Default for Position {
    fn default() -> Position {
        Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle }
    }
}
