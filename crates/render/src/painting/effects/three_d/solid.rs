//! A solid made ready to draw.

use diacraft_color::Rgba;
use kurbo::{Affine, BezPath};

use crate::painting::effects::Silhouette;
use crate::painting::effects::bevel::Shading;

use super::{Face, Homography, Role};

/// A solid made ready to draw.
pub(crate) struct Solid {
    /// Back to front.
    pub faces: Vec<Face>,
    /// Everything the solid covers: its faces together, to be filled by the winding rule.
    pub outline: BezPath,
    /// Takes the shape's own drawing, on paper, to the front face: exact in a parallel or oblique view, and in perspective the straight map that
    /// fits best at the middle of the shape.
    pub front: Affine,
    /// In perspective, the exact map of the page to the front face.
    pub warp: Option<Homography>,
    /// The same two for the shape's plane, where the outline stands at the foot of a top bevel and the line is drawn.
    pub foot: Affine,
    pub foot_warp: Option<Homography>,
    pub color: Rgba,
    /// The silhouette of the flat shape, on paper.
    pub flat: Silhouette,
    /// A top bevel is drawn: the front face is smaller than the shape and the line stands at the foot of the bevel.
    pub top_bevel: bool,
    /// How its faces are lit.
    pub shading: Shading,
    /// The colour and size of the band round the outline, and its path (the solid's outline made one): drawn behind the faces.
    pub contour: Option<(Rgba, f64, BezPath)>,
    /// The colour and size asked for, until the outline is made one.
    pub(super) contour_look: Option<(Rgba, f64)>,
}

impl Solid {
    /// Whether the front face is seen, and not edge on.
    pub(crate) fn shows_front(&self) -> bool {
        self.faces.iter().any(|f| matches!(f.role, Role::Cap(_))) && self.front.determinant().abs() > 1.0e-6
    }
}
