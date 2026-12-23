//! A master's outline for its tile: points in a box `aspect.0` by `aspect.1` with the longer side 1 (y up), the closed paths with the triangles that fill them, and the open ones.

use std::sync::Arc;

use crate::edit::geom::P;
use crate::window::icons::Base;

/// A master's outline for its tile: points in a box `aspect.0` by `aspect.1` with the longer side 1 (y up), the closed paths with the
/// triangles that fill them, and the open ones.
#[derive(Debug, PartialEq)]
pub struct Figure {
    pub aspect: (f64, f64),
    pub areas: Vec<(Vec<P>, Vec<[usize; 3]>)>,
    pub lines: Vec<Vec<P>>,
    /// Avoid acute miter spikes in the tiny Four-Way Arrow preview. The contour is unchanged.
    pub separate_strokes: bool,
    /// The line pattern `lines` are drawn with (`tile_ends::dashes`): 1 solid, 2 to 23 the table's.
    pub pattern: u8,
    /// The solid marks of a one-dimensional master's line ends: closed polygons, filled with ink, with the triangles that fill them.
    pub fills: Vec<(Vec<P>, Vec<[usize; 3]>)>,
    /// Its hollow and open marks, as polylines, always drawn whole (a hollow one repeats its first point at its end).
    pub marks: Vec<Vec<P>>,
}

/// What a tile shows.
#[derive(Clone, Debug)]
pub enum Art {
    /// A figure drawn in code.
    Icon(Base),
    /// The master's own outline.
    Outline(Arc<Figure>),
    /// A box of the master's default size, for a master whose outline could not be read.
    Box(f64, f64),
    /// The master's icon, a texture of this size in pixels.
    Image(egui::TextureId, (f32, f32)),
}

impl Figure {
    /// About how many bytes its points and triangles take: what the window's cache of figures charges for it (`cache`).
    pub fn held_bytes(&self) -> usize {
        let filled = |parts: &[(Vec<P>, Vec<[usize; 3]>)]| {
            parts.iter().map(|(p, t)| p.len() * size_of::<P>() + t.len() * size_of::<[usize; 3]>()).fold(0_usize, usize::saturating_add)
        };
        let stroked = |parts: &[Vec<P>]| parts.iter().map(|p| p.len() * size_of::<P>()).fold(0_usize, usize::saturating_add);
        [filled(&self.areas), stroked(&self.lines), filled(&self.fills), stroked(&self.marks)]
            .into_iter()
            .fold(size_of::<Figure>(), usize::saturating_add)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/figure/tests.rs"]
mod tests;
