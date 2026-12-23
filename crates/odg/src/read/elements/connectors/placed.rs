//! **How the standard glue points of a shape whose element says no flips of its own are named** (under the bullet on flips, item 6): by the place the point has.

use crate::read::glue_row_beside;

/// **How the standard glue points of a shape whose element says no flips of its own are named** (under the bullet on flips, item 6): by the place the
/// point has. `beside` is [`glue_row_beside`]'s flag for the element as it is written, and `across` the flips of the model's rows against the element's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    pub beside: bool,
    pub across: (bool, bool),
}

impl Placed {
    /// The glue id of the standard row `row`.
    pub(crate) fn id(self, row: u32) -> u32 {
        glue_row_beside(mirrored_row(row, self.across), self.beside)
    }

    /// The row the glue id `id` of a standard point names: [`Placed::id`]'s inverse.
    pub(crate) fn row(self, id: u32) -> u32 {
        mirrored_row(glue_row_beside(id, self.beside), self.across)
    }
}

/// A row mirrored across its shape's frame along each axis of `across` (x, y): of the four standard rows, 1 and 3 change places across x and 0 and 2 across y. Any other row stays.
pub(crate) fn mirrored_row(row: u32, (x, y): (bool, bool)) -> u32 {
    match row {
        1 if x => 3,
        3 if x => 1,
        0 if y => 2,
        2 if y => 0,
        n => n,
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/read/elements/connectors/placed/kani_proofs.rs"]
mod kani_proofs;
