//! How the words of a part are written: the size of the letters in units, their ink, and where they stand across the part (0 left, 1 centre, 2 right).

use crate::draw::decor::Ink;

/// The size of the letters on a tag, in units: 9 points.
const LETTERS: f64 = 12.0;

/// How the words of a part are written: the size of the letters in units, their ink, and where they stand across the part (0 left, 1 centre, 2 right).
#[derive(Clone, Copy, Debug)]
pub(in crate::draw::data_graphic) struct Letters {
    pub size: f64,
    pub ink: Ink,
    pub align: u8,
}

impl Default for Letters {
    /// The letters of a tag: paper white, in the middle.
    fn default() -> Letters {
        Letters { size: LETTERS, ink: Ink::Paper, align: 1 }
    }
}
