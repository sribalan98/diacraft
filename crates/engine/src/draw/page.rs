//! A page: its size, setup, paper, grid and rulers, fit and scale, index and layers.

pub mod layers;
pub mod paper;
pub mod ruler_grid;

pub(crate) mod drop_scale;
pub(super) mod fit_drawing;
pub(super) mod page_fit;
pub(crate) mod page_index;
pub(super) mod page_setup;
pub(crate) mod page_sized;
pub(super) mod pages;
pub(super) mod written;
