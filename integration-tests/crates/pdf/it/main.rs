//! The PDF crate's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Documents are built in code with the testkit, exported, and read back with the shared PDF reader and interpreter (`craft-pdf`), which know
//! nothing of the writer; `independent` also asks poppler's tools, where the machine has them. Every assertion is a value: a position in
//! points, a colour, the characters a glyph stands for.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts and byte values"
)]

mod arrow_shadows;
mod custom_patterns;
mod effects;
mod hostile;
mod independent;
mod line_end_fill;
mod pdf;
mod print;
mod readback;
mod support;
