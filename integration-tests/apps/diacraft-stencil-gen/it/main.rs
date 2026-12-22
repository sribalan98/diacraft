//! The generator's integration tests: they run the built `diacraft-stencil-gen` and look at the files it writes. One test binary, each file a module (AGENTS.md: one test binary per crate).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts, sizes and byte values"
)]

#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod other_maths;
