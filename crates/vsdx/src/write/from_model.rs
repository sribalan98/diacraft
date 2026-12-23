//! A drawing with no file to splice into: the package of a new drawing, the model writer's plan and trees, the root style of a model written from nothing.

pub(super) mod held;
pub(super) mod model;
pub(super) mod root;
pub(super) mod skeleton;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/vsdx/src/write/from_model/kani_proofs.rs"]
mod kani_proofs;
