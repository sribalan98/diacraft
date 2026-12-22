//! The proofing tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! craft-proof's folders, packs and loaded dictionaries are the process's: nextest runs each test in a process of its own, and `support::held` keeps one test at a time
//! under a plain `cargo test`. No test reads the system's dictionaries or the person's settings: each makes its own dictionaries in code.
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]

mod check;
mod dicts;
mod fuzz;
mod import;
mod shipped;
mod sources;
mod support;
