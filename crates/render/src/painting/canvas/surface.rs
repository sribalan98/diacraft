//! A drawing context of the rasteriser, and where it lies in the frame.

use kurbo::Affine;
use vello_cpu::{Pixmap, RenderContext, RenderSettings, Resources};

/// A drawing context of the rasteriser, and where it lies in the frame.
pub(super) struct Surface {
    pub(super) ctx: RenderContext,
    /// Paper inches to this surface's pixels.
    pub(super) to_px: Affine,
    /// The surface's left top corner in the frame's pixels.
    pub(super) origin: (i32, i32),
    pub(super) width: u16,
    pub(super) height: u16,
}

impl Surface {
    pub(super) fn new(width: u16, height: u16, view: Affine, origin: (i32, i32)) -> Surface {
        let settings = RenderSettings { num_threads: 0, ..RenderSettings::default() };
        let ctx = RenderContext::new_with(width, height, settings);
        let mut surface = Surface { ctx, to_px: view, origin, width, height };
        surface.through(view);
        surface
    }

    /// Draws through `view` (paper inches to the frame's pixels) from now on.
    pub(super) fn through(&mut self, view: Affine) {
        self.to_px = Affine::translate((-f64::from(self.origin.0), -f64::from(self.origin.1))) * view;
        self.ctx.set_transform(self.to_px);
    }

    pub(super) fn render(mut self) -> Pixmap {
        let mut target = Pixmap::new(self.width, self.height);
        let mut resources = Resources::new();
        self.ctx.flush();
        self.ctx.render(&mut target, &mut resources);
        target
    }
}
