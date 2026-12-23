//! A control handle: a named row of the `Control` section.

use super::F;

/// A control handle: a named row of the `Control` section. `con` holds the two behaviour codes (`XCon`, `YCon`): 0 follows the size in proportion, 1 the same and fixed,
/// 2 is kept from the left or bottom edge, 3 from the centre, 4 from the right or top edge; 5 more is the same and hidden.
#[derive(Clone, Copy)]
pub(in crate::stencil::families::tables::family_extras) struct Handle {
    pub row: F,
    pub x: F,
    pub y: F,
    pub con: (u8, u8),
    /// Whether the handle glues to shapes (`CanGlue`).
    pub glue: bool,
    /// DiaCraft's words for the handle (`Prompt`).
    pub tip: F,
}

impl Handle {
    /// The handle glues to shapes.
    pub(in crate::stencil::families::tables::family_extras) const fn glues(mut self) -> Handle {
        self.glue = true;
        self
    }
}
