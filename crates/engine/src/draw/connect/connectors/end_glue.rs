//! What an end of a connector is glued to.

/// What an end of a connector is glued to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndGlue {
    /// Connection point `index` of shape `shape` (`ToPart` 100 plus the `IX`).
    Point { shape: u32, index: u32 },
    /// The whole of shape `shape`, which has no connection point to glue to (`ToPart` 3): the end's cells hold the `_WALKGLUE` formulas with a place as their result, which the
    /// engine puts on the shape's box.
    Whole { shape: u32 },
}

impl EndGlue {
    /// The `ID` of the shape the end is glued to.
    pub fn shape(self) -> u32 {
        match self {
            EndGlue::Point { shape, .. } | EndGlue::Whole { shape } => shape,
        }
    }
}
