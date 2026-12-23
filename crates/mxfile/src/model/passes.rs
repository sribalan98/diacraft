//! The passes over a page's cells and what they build: parents first, then children first, what waits for the last page, the builder, the cells it
//! makes, the bytes of the model and the stand-ins it counts.

pub(super) mod approx;
pub(super) mod builder;
pub(super) mod cost;
pub(super) mod fixups;
pub(super) mod fronts;
pub(super) mod kit;
pub(super) mod shapes;
pub(super) mod walk;
