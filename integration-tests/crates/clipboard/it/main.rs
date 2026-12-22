//! The clipboard against clients and an X server of the tests' own: no test touches a real clipboard, a display or a bus, but for the Windows client's
//! tests (`windows.rs`), which are ignored and run by hand on Windows.
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]

mod fake;
mod filelist;
mod format;
mod fuzzed;
mod item;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "emscripten"))))]
mod pipe;
mod service;
mod system;
mod text;
mod webmap;
#[cfg(windows)]
mod windows;
mod x11;
mod xserver;
