#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts, sizes and byte values"
)]
mod admission;
mod connectors;
mod corrections;
mod geometry;
mod groups;
mod identity;
mod repairs;
mod styles;
mod support;
mod text;

mod kept;
mod labels;

mod freehand;

mod images;

mod image_memory;

mod frames;

mod gaps;

mod compatibility;
mod hostile;
mod properties;
mod work;

mod fuzz;

mod memory;

mod vectors;
