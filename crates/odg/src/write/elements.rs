//! A shape's element as the save writes it: the attributes it owns, its frame and transform, its outline, its layer, new shapes, groups and
//! pictures.

pub(super) mod frame;
pub(super) mod geometry;
pub(crate) mod groups;
pub(super) mod layers;
pub(crate) mod own;
pub(super) mod picture;
pub(super) mod shapes;
pub(super) mod transform;
