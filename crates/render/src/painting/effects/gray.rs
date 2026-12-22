//! Black and white: a print's colours as the greys of the same lightness, for the Print view's **Black and white**.
//!
//! The grey of a colour is its luma by BT.601's weights on the sRGB-encoded values, those of `ColorTransform::Gray`, worked in whole numbers
//! by [`diacraft_color::luma`] ([`crate::output::print::PrintColor::Grayscale`]). Everything a sheet draws is turned, the colours a theme gives
//! included, and alpha is kept. A sheet drawn as pixels ([`crate::Renderer::render_sheet`], the preview) is drawn in colour and each pixel
//! turned after; a sheet drawn onto a target ([`crate::output::print::draw_sheet`], the PDF a printer is given) has its colours turned as they are
//! handed over ([`Grayed`]). The luma is a weighted mean, so both ways give the same result, premultiplied alpha included. **Ours**
//! (in `docs/commands/file.md`): no specification says how a print in black and white is drawn.

use std::sync::Arc;

use kurbo::{Affine, BezPath, Rect, Stroke};
use vello_cpu::Pixmap;

use crate::painting::target::{Gradient, GradientStop, Layer, Paint, Refused, Target, TextRun};

/// A target that hands every colour on to `inner` as its grey: what a sheet in black and white is drawn onto when it is not drawn as pixels.
/// A blur or a layer is then made of grey paints, so its pictures are grey too.
///
/// Everything else is `inner`'s: its units, its size, its clips, its layers and blurs, its text. **It blurs only where `inner` also draws
/// masked layers** (as a PDF, the one target a print is written to, does): its blurs are opened and closed ([`Target::push_blur`]), since a
/// closure of its own drawing cannot be handed to `inner`'s [`Target::blurred`].
pub(crate) struct Grayed<'t, T: Target> {
    inner: &'t mut T,
}

impl<'t, T: Target> Grayed<'t, T> {
    pub(crate) fn new(inner: &'t mut T) -> Grayed<'t, T> {
        Grayed { inner }
    }
}

impl<T: Target> Target for Grayed<'_, T> {
    fn to_px(&self) -> Affine {
        self.inner.to_px()
    }

    fn size(&self) -> (f64, f64) {
        self.inner.size()
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, even_odd: bool) {
        self.inner.fill(path, &gray_paint(paint), even_odd);
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, paint_transform: Affine) {
        self.inner.fill_with_paint_transform(path, &gray_paint(paint), even_odd, paint_transform);
    }

    fn stroke(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint) {
        self.inner.stroke(path, stroke, &gray_paint(paint));
    }

    fn min_stroke(&self) -> f64 {
        self.inner.min_stroke()
    }

    fn blurred<F: FnOnce(&mut Self)>(&mut self, sigma: f64, draw: F) {
        self.inner.push_blur(sigma);
        draw(self);
        self.inner.pop_blur();
    }

    fn push_blur(&mut self, sigma: f64) {
        self.inner.push_blur(sigma);
    }

    fn pop_blur(&mut self) {
        self.inner.pop_blur();
    }

    fn can_blur(&self) -> bool {
        self.inner.can_blur() && self.inner.can_mask()
    }

    fn blur_pixels_per_unit(&self) -> f64 {
        self.inner.blur_pixels_per_unit()
    }

    fn can_mask(&self) -> bool {
        self.inner.can_mask()
    }

    fn push_mask(&mut self, layer: &Layer) {
        self.inner.push_mask(layer);
    }

    fn mask_content(&mut self) {
        self.inner.mask_content();
    }

    fn pop_mask(&mut self) {
        self.inner.pop_mask();
    }

    fn push_transform(&mut self, transform: Affine) {
        self.inner.push_transform(transform);
    }

    fn pop_transform(&mut self) {
        self.inner.pop_transform();
    }

    fn layer_pixels(&self, layer: &Layer) -> Option<u64> {
        self.inner.layer_pixels(layer)
    }

    fn push_clip(&mut self, path: &BezPath) {
        self.inner.push_clip(path);
    }

    fn pop_clip(&mut self) {
        self.inner.pop_clip();
    }

    fn image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        self.inner.image(&Arc::new(gray_pixmap(image)), place);
    }

    fn mark(&self) -> usize {
        self.inner.mark()
    }

    fn rewind(&mut self, mark: usize) {
        self.inner.rewind(mark);
    }

    fn wants_text(&self) -> bool {
        self.inner.wants_text()
    }

    fn text_run(&mut self, run: &TextRun<'_>) -> bool {
        self.inner.text_run(&TextRun { color: run.color.gray(), ..*run })
    }

    fn pixel_rect(&self) -> Rect {
        self.inner.pixel_rect()
    }

    fn blur_layer_pixels(&self, paper: Rect, spread_px: f64) -> u64 {
        self.inner.blur_layer_pixels(paper, spread_px)
    }

    fn paper_view(&self) -> Option<Rect> {
        self.inner.paper_view()
    }

    fn check(&self, path: &BezPath, margin_px: f64) -> Result<bool, Refused> {
        self.inner.check(path, margin_px)
    }

    fn bring_in(&self, path: BezPath, stroke: bool, margin_px: f64) -> Result<Option<(BezPath, bool)>, Refused> {
        self.inner.bring_in(path, stroke, margin_px)
    }
}

/// `paint` in greys: a colour, or every stop of a gradient.
pub(crate) fn gray_paint(paint: &Paint) -> Paint {
    match paint {
        Paint::Solid(c) => Paint::Solid(c.gray()),
        Paint::Gradient(g) => Paint::Gradient(Gradient {
            kind: g.kind,
            stops: g.stops.iter().map(|s| GradientStop { offset: s.offset, color: s.color.gray() }).collect(),
        }),
    }
}

/// `image` in greys, pixel by pixel, alpha kept (a premultiplied pixel stays one: its grey is never above its alpha).
pub(crate) fn gray_pixmap(image: &Pixmap) -> Pixmap {
    let mut grey = image.clone();
    diacraft_color::gray_pixels(grey.data_as_u8_slice_mut());
    grey
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/effects/gray/tests.rs"]
mod tests;
