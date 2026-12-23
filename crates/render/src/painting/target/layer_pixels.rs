//! The whole pixels of a target that a layer takes: the left top corner, in the target's units, and the size.

/// The whole pixels of a target that a layer takes: the left top corner, in the target's units, and the size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerPixels {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl LayerPixels {
    /// How many pixels there are.
    pub fn count(&self) -> u64 {
        u64::from(self.width).saturating_mul(u64::from(self.height))
    }
}
