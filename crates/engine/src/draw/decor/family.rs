//! The two families of designs.

/// The designs of a family that were drawn from the boards, which come first in it: twelve designs a board.
const BOARD_DESIGNS: usize = 24;

/// The two families of designs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Background,
    Border,
}

impl Family {
    pub(super) fn word(self) -> &'static str {
        match self {
            Family::Background => "background",
            Family::Border => "border",
        }
    }

    /// The folder of the design boards this family was drawn from.
    fn board_group(self) -> &'static str {
        match self {
            Family::Background => "page-backgrounds",
            Family::Border => "borders-and-titles",
        }
    }
}

/// The board a design was drawn from, and its row and column on it (twelve designs a board, four across): the `index` is its place among the family's. `None` for a design drawn from no
/// board (the Sketch Paper).
pub(crate) fn board_place(family: Family, index: usize) -> Option<(String, usize, usize)> {
    (index < BOARD_DESIGNS).then(|| {
        let board = format!("{}/folio-a-0{}", family.board_group(), index / 12 + 1);
        (board, index % 12 / 4 + 1, index % 4 + 1)
    })
}
