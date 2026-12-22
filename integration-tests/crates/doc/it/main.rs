//! The document model's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts and byte values, and small test vectors"
)]
#![expect(clippy::module_inception, reason = "a test module may share its area's name")]

mod catalogue;
mod data;
mod held;
mod lang;
mod parts;
mod sheet;
