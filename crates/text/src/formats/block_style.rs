//! The block's format with numbers made safe.

use crate::formats::Sanitizer;
use crate::model::{BlockFormat, Rgba};

/// The block's format with numbers made safe.
#[derive(Clone, Debug)]
pub(crate) struct BlockStyle {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    /// 0 top, 1 middle, 2 bottom.
    pub valign: u8,
    pub default_tab: f64,
    pub height: Option<f64>,
    pub background: Option<(Rgba, f64)>,
}

impl BlockStyle {
    pub fn new(b: &BlockFormat, san: &mut Sanitizer) -> BlockStyle {
        BlockStyle {
            left: san.len(b.left_margin, 0.0),
            right: san.len(b.right_margin, 0.0),
            top: san.len(b.top_margin, 0.0),
            bottom: san.len(b.bottom_margin, 0.0),
            valign: match b.vertical_align {
                1 => 1,
                2 => 2,
                // 0 is the top, and so is anything of 3 or more.
                _ => 0,
            },
            default_tab: san.len(b.default_tab_stop, 0.0),
            height: b.height.map(|h| san.len(h, 0.0)),
            background: b.background.map(|(c, t)| (c, san.share(t, 0.0).clamp(0.0, 1.0))),
        }
    }
}
