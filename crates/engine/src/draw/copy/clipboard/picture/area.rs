//! A part of the paper a picture covers: whole pixels for shapes, the page for a page.

use super::PICTURE_PPI;
use diacraft_render::export::PageLayout;
use kurbo::Affine;

/// A part of the paper a picture covers: whole pixels for shapes, the page for a page.
#[derive(Clone, Copy, Debug)]
pub(super) struct Area {
    pub(super) left: f64,
    pub(super) bottom: f64,
    pub(super) right: f64,
    pub(super) top: f64,
}

impl Area {
    /// The layout of the area at `units` to the inch.
    pub(super) fn layout(&self, units: f64) -> PageLayout {
        let to_px = Affine::new([units, 0.0, 0.0, -units, -self.left * units, self.top * units]);
        PageLayout { to_px, width: (self.right - self.left) * units, height: (self.top - self.bottom) * units }
    }

    /// The size in whole pixels of a bitmap of the area.
    pub(super) fn pixels(&self) -> (f64, f64) {
        (((self.right - self.left) * PICTURE_PPI - 1.0e-6).ceil().max(1.0), ((self.top - self.bottom) * PICTURE_PPI - 1.0e-6).ceil().max(1.0))
    }
}
