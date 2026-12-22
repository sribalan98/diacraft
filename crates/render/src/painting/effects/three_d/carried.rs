//! The fill's outline and the line's path of a shape, carried by the projection of its front face, in the frame the straight map of that face makes: drawn through that map, they are where the face is seen.

use kurbo::{Affine, BezPath};

use super::{FrontArt, Homography};

/// The fill's outline and the line's path of a shape, carried by the projection of its front face, in the frame the straight map of that face
/// makes: drawn through that map, they are where the face is seen.
pub(super) struct Carried {
    pub(super) fill: BezPath,
    pub(super) stroke: BezPath,
}

impl Carried {
    pub(super) fn of(warp: &Homography, to_paper: Affine, to_face: Affine, art: &FrontArt<'_, '_>) -> Option<Carried> {
        let back = to_face.inverse();
        if !back.as_coeffs().iter().all(|c| c.is_finite()) {
            return None;
        }
        let carry = |local: &BezPath| warp.warp(&(to_paper * local.clone())).map(|path| back * path);
        Some(Carried { fill: carry(art.fill_local)?, stroke: carry(art.stroke_local)? })
    }
}
