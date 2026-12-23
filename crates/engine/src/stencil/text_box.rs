//! The text block as shares of the box: left, bottom, width, height.

pub use crate::stencil::model::text_box::{text_box_click_offset, text_box_size};

pub(crate) use crate::stencil::model::text_box::{TEXT_BOX_HEIGHT, text_box_shape, text_transform_cells};
pub(in crate::stencil) use crate::stencil::model::text_box::{rectangle, sides};

/// The text block as shares of the box: left, bottom, width, height.
#[derive(Clone, Copy)]
pub(super) struct TextBox {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) w: f64,
    pub(super) h: f64,
}

impl TextBox {
    /// The whole box.
    pub(super) const FULL: TextBox = TextBox { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
}
