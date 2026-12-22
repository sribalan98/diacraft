//! One of the fifteen designs.

use super::{Drawing, Frame, Ink, Side};

/// One of the fifteen designs.
#[derive(Debug)]
pub struct Design {
    /// A stable lowercase id programs use (`container.add {style}`).
    pub id: &'static str,
    /// The design's name on its board.
    pub name: &'static str,
    /// The board it is drawn from, its row and its column, counted from 1.
    pub board: &'static str,
    pub row: u8,
    pub column: u8,
    /// The side the heading is on when the design is put on a page.
    pub side: Side,
    /// The heading's band along the heading's side, which the members of a fitted container keep clear of: a share of the box's depth and a number of units.
    pub(crate) band: (f64, f64),
    /// The ink the heading's words are written in.
    pub(crate) ink: Ink,
    /// The heading's `HorzAlign`: 0 left, 1 centre.
    pub(crate) align: u8,
    /// The room beside the words, in units.
    pub(crate) padding: f64,
    pub(super) draw: fn(&Frame) -> Drawing,
}

/// A design is the design of its id: the table holds each once.
impl PartialEq for Design {
    fn eq(&self, other: &Design) -> bool {
        self.id == other.id
    }
}
