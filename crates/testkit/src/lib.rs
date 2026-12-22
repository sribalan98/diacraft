//! DiaCraft test helpers: hostile values for fuzzing the command registry, a builder for documents, a builder for packages
//! (`.vsdx` files made in code), a builder for theme parts, an encoder for draw.io files (`mxfile`), the hostile-file sweeps of every format (`door`), ready-made documents and sessions, and the Rust sources of a module (`sources`).
//!
//! This crate may only be used as a dev-dependency (`cargo xtask layers` enforces it). It is test
//! support: a fixture that cannot be built fails the test that asked for it, as an assertion does.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the test builders' picture and media sizes are bounded"
)]

pub mod build;
pub mod door;
pub mod fixtures;
pub mod sources;
pub mod strategies;

pub(crate) mod formats;

pub use build::book_glue;
pub use build::package;
pub use build::picture;
pub use build::theme;
pub use formats::mxfile;
pub use formats::scenejson;
pub use formats::scenejson_media;
pub use strategies::model;
