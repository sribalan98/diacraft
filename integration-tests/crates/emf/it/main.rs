//! The EMF writer's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! The writer is called with the `Target` calls each vector of gives, and its bytes are held to the records the
//! vector lists, then read back with DiaCraft's own metafile reader (`diacraft_metafile`), which knows nothing of the writer: frames, colours,
//! path points, widths and text places.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]

mod fills;
mod fuzz;
mod outlines;
mod pens;
mod pictures;
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "test vectors write EMF+ and EMF record fields from known values"
)]
mod plus;
mod refusals;
mod seethrough;
mod strokes;
mod support;
mod text;
