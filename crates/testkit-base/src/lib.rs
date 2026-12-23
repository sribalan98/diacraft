//! DiaCraft test helpers with no DiaCraft types: a hand-written ZIP writer, seeded streams, memory and child-process probes, and the programs tests run.
//!
//! Other crates use this one only as a dev-dependency, and the testkit as a normal one (`cargo xtask layers` enforces both). It depends on no
//! crate of the workspace, so every crate may take it, the standalone ones included. It is test support: a fixture that cannot be built fails
//! the test that asked for it, as an assertion does.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    reason = "test helpers write fixture sizes, counts and names that are small and bounded by the test that asks for them, and seeded streams take low bits on purpose"
)]

pub mod base64;
pub mod cost;
pub mod rng;
pub mod tool;
pub mod tsv;
pub mod zip;
