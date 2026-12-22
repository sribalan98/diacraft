//! Deterministic scene-to-paper mapping. Source units have no asserted physical scale.
mod bounds;
pub(crate) mod page_transform;

pub(crate) use bounds::{Bounds, source_point};
pub(crate) use page_transform::PageTransform;
#[derive(Debug, Clone, Copy)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/scenejson/src/geom/kani_proofs.rs"]
mod kani_proofs;
