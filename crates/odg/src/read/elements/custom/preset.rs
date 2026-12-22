//! Preset shape geometry for custom shapes whose `draw:type` is `ooxml-<name>` and that have no path, ported from DeckCraft
//! (`docs/provenance.md` has the row and what changed). Each outline is a construction of its own from the look of the shape and the meaning of its
//! adjust values, not a copy of ECMA-376's formula tables, so it may differ from the annex's by the shape's fine detail; the adjust values are in the
//! file convention (ratios in 1/100,000, angles in 1/60,000 degree).
//!
//! **Bounded work.** A preset's path has a fixed number of segments, and `kurbo` cuts its arcs into cubic segments to a tolerance, whose number grows
//! with the sixth root of the arc's radius over the tolerance. [`geometry_of`] builds a preset in a box of at most 1,000 design units on a side
//! whatever the frame's size (the reader takes shares of it), and holds each adjust value to [`MOST_ADJUST`], so a hostile value cannot make a radius
//! that cuts an arc into millions of segments. A value that is not finite is 0.
mod build;
mod builder;
mod catalog;
mod extra;
mod shapes;

use build::build;
use builder::{Corner, Dir, Pb, corner_rect, fill, fill_eo, fill_only, mid_sites, orient, shade, simple, stroke_only, vis};
use catalog::Handle;
pub(crate) use catalog::{FillMode, Geometry};
use kurbo::{Arc, BezPath, Point, Vec2};

/// The largest an adjust value may be: ECMA-376's own values stay under a million.
pub(crate) const MOST_ADJUST: f64 = 1.0e8;

/// The size of the box a preset is built in, on its longer side.
const DESIGN: f64 = 1_000.0;

/// The geometry of the preset `name` for a frame of `w` by `h` (any unit) with adjust values `adjust`, in a box whose longer side is
/// [`DESIGN`], and the box's size: a coordinate of the geometry over that size is the share of the frame. `None` for a name the gallery does
/// not hold, or a frame with no area.
pub(crate) fn geometry_of(name: &str, w: f64, h: f64, adjust: &[f64]) -> Option<(Geometry, f64, f64)> {
    if !(w.is_finite() && h.is_finite()) || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let scale = DESIGN / w.max(h);
    let (dw, dh) = (w * scale, h * scale);
    let held: Vec<f64> = adjust.iter().take(32).map(|v| if v.is_finite() { v.clamp(-MOST_ADJUST, MOST_ADJUST) } else { 0.0 }).collect();
    build(name, dw, dh, &held).map(|g| (g, dw, dh))
}
