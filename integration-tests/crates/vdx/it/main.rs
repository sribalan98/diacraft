//! The test vectors, with XML made here: no file of another program is a fixture.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast sizes and counts checked against the reader limits, and small test vectors"
)]

mod document;
mod hostile;
mod pictures;
mod sections;
mod shapes;
mod support;
mod text;
