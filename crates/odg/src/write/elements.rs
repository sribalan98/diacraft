//! A shape's element as the save writes it: the attributes it owns, its frame and transform, its outline, its layer, new shapes, groups and
//! pictures.

pub(crate) mod deletions;
pub(crate) mod drawn_frame;
pub(super) mod frame;
pub(super) mod geometry;
pub(crate) mod groups;
pub(super) mod layers;
pub(crate) mod own;
pub(super) mod picture;
pub(crate) mod picture_words;
pub(crate) mod shapes;
pub(super) mod transform;
