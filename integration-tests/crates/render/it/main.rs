//! The render crate's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Every test builds a small document in code with the testkit, draws it, and asserts **pixels**: the colour at a place, named in paper
//! inches. Each names the wrong picture it catches (the vectors
//!). No reference image from the reference app is
//! used, and no test depends on a font the machine has: text tests use the bundled faces, and assert only where ink is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded pixel sizes from f64, counts and byte values"
)]
#![expect(clippy::module_inception, reason = "a test module may share its area's name")]

mod cells;
mod frames;
mod lettering;
mod output;
mod painting;
mod support;
