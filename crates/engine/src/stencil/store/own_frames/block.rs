//! The text block: its pin, its size and its angle; the local pin is its middle.

use super::Point;

/// The text block: its pin, its size and its angle; the local pin is its middle.
pub(super) struct Block {
    pub(super) pin: Point,
    pub(super) size: Point,
    pub(super) angle: Option<&'static str>,
    /// Whether the block has no margins; else it keeps the ones the family made.
    pub(super) bare: bool,
}

impl Block {
    pub(super) fn new(pin: Point, size: Point) -> Block {
        Block { pin, size, angle: None, bare: false }
    }
}
