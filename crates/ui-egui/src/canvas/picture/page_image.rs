//! A picture of a page, drawn and uploaded.

use std::time::Duration;

use egui::{Rect, TextureHandle, pos2};

use super::Coverage;

/// A picture of a page, drawn and uploaded.
pub struct PageImage {
    pub(super) texture: TextureHandle,
    pub page: u32,
    pub revision: u64,
    pub generation: u64,
    /// Device pixels to a paper inch.
    pub px_per_inch: f64,
    pub covers: Coverage,
    /// It was drawn within the moving limits and is to be drawn again at rest.
    pub rough: bool,
    pub size: [usize; 2],
    /// How many of its pixels are not clear: a picture of nothing has none.
    pub lit: usize,
    /// How many shapes and text blocks it left out for want of time (the frame's time, the text's time, or the characters of text).
    pub left_out: usize,
    /// Which asking for it comes next and when, by the window's clock: only for a picture drawn at rest that left something out, while asking
    /// again may reach further.
    pub again: Option<(u8, Duration)>,
}

impl PageImage {
    /// The texture to paint.
    pub fn texture_id(&self) -> egui::TextureId {
        self.texture.id()
    }

    /// Where the image lies on the screen when the page is at `page_rect` and `scale` points make an inch.
    pub fn screen_rect(&self, page_rect: Rect, scale: f64) -> Rect {
        let at = |x: f64, y: f64| pos2((f64::from(page_rect.min.x) + x * scale) as f32, (f64::from(page_rect.max.y) - y * scale) as f32);
        Rect::from_min_max(at(self.covers.x0, self.covers.y1), at(self.covers.x1, self.covers.y0))
    }
}
