//! The paint and the text settings an element passes to the elements inside it.

use super::{Anchor, Paint};
use craft_geom::FillRule;
use kurbo::{Cap, Join};

/// The paint and the text settings an element passes to the elements inside it.
#[derive(Clone, Debug)]
pub(super) struct Style {
    pub(super) fill: Paint,
    pub(super) fill_shown: bool,
    pub(super) fill_rule: FillRule,
    pub(super) stroke: Paint,
    pub(super) stroke_shown: bool,
    pub(super) stroke_width: f64,
    pub(super) dashes: Vec<f64>,
    pub(super) dash_offset: f64,
    pub(super) cap: Cap,
    pub(super) join: Join,
    pub(super) miter: f64,
    pub(super) visible: bool,
    pub(super) font_size: f64,
    pub(super) bold: bool,
    pub(super) anchor: Anchor,
}

impl Default for Style {
    /// SVG's initial values.
    fn default() -> Style {
        Style {
            fill: Paint::Colour([0, 0, 0]),
            fill_shown: true,
            fill_rule: FillRule::NonZero,
            stroke: Paint::None,
            stroke_shown: true,
            stroke_width: 1.0,
            dashes: Vec::new(),
            dash_offset: 0.0,
            cap: Cap::Butt,
            join: Join::Miter,
            miter: 4.0,
            visible: true,
            font_size: 16.0,
            bold: false,
            anchor: Anchor::Start,
        }
    }
}
