//! A masked layer ([`Target::push_mask`](crate::painting::target::Target::push_mask)): what a glow, soft edges, a reflection and an inner shadow are drawn in.

use kurbo::{Affine, Rect};

use crate::frames::limits::COORD_LIMIT_PX;

use super::LayerPixels;

/// A masked layer ([`Target::push_mask`](crate::painting::target::Target::push_mask)): what a glow, soft edges, a reflection and an inner shadow are drawn in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// The part of the paper, in paper inches, the layer can paint in.
    pub area: Rect,
    /// How far past what is seen, in paper inches, a pixel outside can still be drawn on one inside: the reach of the layer's blur.
    pub reach: f64,
    /// Whether the content shows where the mask has **no** ink (a glow, which is outside its shape, and an inner shadow, which is outside its
    /// moved shape), or where it has (soft edges, a reflection's fade). The mask is painted black on nothing for the first and white on nothing
    /// for the second, so that a writer of luminance masks can take it as it is.
    pub outside: bool,
    /// The opacity of the whole layer, 0 to 1.
    pub opacity: f64,
}

impl Layer {
    /// The pixels the layer takes of a target of `size` (its own units) seen through `to_px`: its area, cut to the target and the layer's reach
    /// past it, rounded out to whole units. `None` when nothing of it is seen. The answer depends on the whole target and the layer only, so a
    /// frame drawn in bands makes the same layer in each.
    pub fn pixels(&self, to_px: Affine, size: (f64, f64)) -> Option<LayerPixels> {
        let px = to_px.transform_rect_bbox(self.area);
        let [a, b, c, d, ..] = to_px.as_coeffs();
        let reach = (self.reach * a.hypot(b).max(c.hypot(d))).max(0.0);
        let seen = Rect::new(0.0, 0.0, size.0, size.1);
        if !(px.x0.is_finite() && px.y0.is_finite() && px.x1.is_finite() && px.y1.is_finite() && reach.is_finite()) {
            return None;
        }
        let shown = px.intersect(seen);
        if !(shown.width() > 0.0 && shown.height() > 0.0) {
            return None;
        }
        let cut = px.intersect(seen.inflate(reach, reach));
        let (x0, y0, x1, y1) = (cut.x0.floor(), cut.y0.floor(), cut.x1.ceil(), cut.y1.ceil());
        // Inside the coordinates a target takes, so the casts keep them.
        if x0.abs() > COORD_LIMIT_PX || y0.abs() > COORD_LIMIT_PX || x1.abs() > COORD_LIMIT_PX || y1.abs() > COORD_LIMIT_PX {
            return None;
        }
        Some(LayerPixels { x: x0 as i32, y: y0 as i32, width: (x1 - x0) as u32, height: (y1 - y0) as u32 })
    }
}
