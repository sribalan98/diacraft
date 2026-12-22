//! The cells of `Text Block Format`, and the block's height.

use crate::model::Rgba;

/// The cells of `Text Block Format`, and the block's height.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockFormat {
    pub left_margin: f64,
    pub right_margin: f64,
    pub top_margin: f64,
    pub bottom_margin: f64,
    /// `VerticalAlign`: 0 top, 1 middle, 2 bottom, 3 and above top.
    pub vertical_align: u8,
    /// `TextDirection`: 1 sets text down the block, laid out by the `vertical` module; anything else is across.
    pub text_direction: u8,
    /// `DefaultTabStop`, paper inches: automatic tab stops lie at whole multiples of it from the text area's left edge (its right edge in a right-to-left
    /// paragraph).
    pub default_tab_stop: f64,
    /// `TextBkgnd` resolved (`None` for 0 and 255) and `TextBkgndTrans`.
    pub background: Option<(Rgba, f64)>,
    /// The block's height (`TxtHeight` on paper), which vertical alignment and the overflow flag need. `None` lays the text out
    /// in a block exactly as tall as it and its margins, so nothing overflows.
    pub height: Option<f64>,
}

impl Default for BlockFormat {
    fn default() -> Self {
        BlockFormat {
            left_margin: 0.0,
            right_margin: 0.0,
            top_margin: 0.0,
            bottom_margin: 0.0,
            vertical_align: 1,
            text_direction: 0,
            default_tab_stop: 0.5,
            background: None,
            height: None,
        }
    }
}
