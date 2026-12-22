//! A group's width at each size, in points.

use super::Level;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Widths {
    pub full: f32,
    pub compact: f32,
    pub folded: f32,
}

impl Widths {
    /// The width at `level`.
    pub fn at(&self, level: Level) -> f32 {
        match level {
            Level::Full => self.full,
            Level::Compact => self.compact,
            Level::Folded => self.folded,
        }
    }
}
