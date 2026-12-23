//! How a frame is painted: the seam to what it draws on, the `vello_cpu` surface, clipping, fills, lines, effects and pictures.

pub(super) mod canvas;
pub(super) mod clip;
pub(super) mod effects;
pub(crate) mod fill;
pub(crate) mod line;
pub(super) mod picture;
pub(super) mod target;
