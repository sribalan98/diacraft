//! What a caller allows one section to cost, where it allows less than the renderer does (a snap builds the outlines of up to 16 shapes at each pointer move, and a hostile file's rows may hold constructors of tens of thousands of points).

use crate::nurbs::MAX_CURVE_WORK;

/// The most elements the stroke path, or the fill ring, may hold.
pub const MAX_PATH_ELEMENTS: usize = 4_000_000;

/// What a caller allows one section to cost, where it allows less than the renderer does (a snap builds the outlines of up to 16 shapes at each
/// pointer move, and a hostile file's rows may hold constructors of tens of thousands of points).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    /// The work the section may spend on splines, in multiplications (one evaluation of a degree 3 curve costs about 32).
    pub curve_work: u64,
    /// The most elements the stroke path, or the fill ring, may hold.
    pub path_elements: usize,
}

impl Bound {
    /// The bound held to the renderer's: neither limit is more than [`Bound::default`]'s, so that no caller can lift the caps of [`build_paths`](crate::build::build_paths).
    /// [`build_paths_bounded`](crate::build::build_paths_bounded) takes the bound through this.
    #[must_use]
    pub fn clamped(self) -> Bound {
        let renderer = Bound::default();
        Bound { curve_work: self.curve_work.min(renderer.curve_work), path_elements: self.path_elements.min(renderer.path_elements) }
    }
}

impl Default for Bound {
    fn default() -> Bound {
        Bound { curve_work: MAX_CURVE_WORK, path_elements: MAX_PATH_ELEMENTS }
    }
}
