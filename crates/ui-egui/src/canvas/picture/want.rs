//! What the drawing area needs a picture of.

use egui::Rect;

/// The longest side of an image, in pixels, whatever the graphics back end takes: the image is also held to the back end's own limit
/// ([`Want::max_side`]), which a WebGL context or an old adapter can set far below this.
pub const MAX_SIDE_PX: f32 = 8192.0;

/// What the drawing area needs a picture of.
#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub page: u32,
    /// Where the page is on the screen, in points, and how many points make an inch.
    pub page_rect: Rect,
    pub scale: f64,
    /// The drawing area, in points.
    pub area: Rect,
    /// Device pixels to a point.
    pub ppp: f32,
    /// The longest side of a texture the graphics back end takes, in pixels (`egui`'s `max_texture_side`): **a texture past it makes egui panic, and
    /// on the web nothing catches that**, so no image is planned with a side over it. It is held to [`MAX_SIDE_PX`] as well.
    pub max_side: f32,
}

impl Want {
    /// The longest side an image may have, in pixels: the back end's limit, and never more than [`MAX_SIDE_PX`]. A limit that is not a number
    /// above 2 plans no image at all.
    pub(crate) fn side_limit(&self) -> f32 {
        if self.max_side.is_finite() { self.max_side.min(MAX_SIDE_PX) } else { MAX_SIDE_PX }
    }
}
