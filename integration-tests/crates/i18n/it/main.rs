//! The language crate's integration tests: one binary, each file a module.
//!
//! A test that installs catalogs or sets the language changes what the whole process looks up, so these run one to a process (cargo nextest).
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]

mod caps;
mod fetched;
mod folder;
mod italian;
mod listed_rows;
mod macros;
mod negotiate;
mod offered;
