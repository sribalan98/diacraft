//! The outlines of one run's glyphs, placed in the block's frame.

use diacraft_text::GlyphRun;
use kurbo::{Affine, BezPath};

use crate::frames::frame::Frame;
use crate::frames::limits::MAX_GLYPHS_PER_BLOCK;
use crate::frames::skips::SkipKind;
use crate::painting::target::Target;

impl<T: Target> Frame<'_, '_, '_, T> {
    pub(super) fn glyph_outlines(&mut self, run: &GlyphRun, glyphs: &mut usize, who: &dyn Fn() -> String) -> BezPath {
        let scale = run.size / run.face.units_per_em().max(1.0);
        let lying = if run.turned { Affine::rotate(-std::f64::consts::FRAC_PI_2) } else { Affine::IDENTITY };
        let mut combined = BezPath::new();
        for g in &run.glyphs {
            if *glyphs >= MAX_GLYPHS_PER_BLOCK {
                self.cx.note(SkipKind::GlyphsCut, who);
                break;
            }
            let Some(outline) = self.caches.outline(&run.face, g.gid) else {
                continue;
            };
            *glyphs += 1;
            // A glyph is its outline scaled by size over units per em (x also by `x_scale`), sheared for a made-up slant, turned a quarter
            // clockwise about its origin when it lies on its side in vertical text, and moved to its point; its y is already up
            // (`laid.rs`).
            let shear = Affine::new([1.0, 0.0, run.slant, 1.0, 0.0, 0.0]);
            let place = Affine::translate((g.x, g.y)) * lying * shear * Affine::scale_non_uniform(scale * run.x_scale, scale);
            combined.extend((place * (*outline).clone()).elements().iter().copied());
        }
        combined
    }
}
