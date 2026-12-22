//! The DiaCraft desktop app, as a library so its parts can be tested without a window.
//!
//! The start: [`args`], [`logging`], [`sentinel`] and [`startup`]. The window's graphics: [`graphics`], the tries of [`fallback`], the
//! [`marker`] of tests that never returned, and [`failure`] when every try fails. The desktop's services the window uses: [`control_server`],
//! [`dialogs`], [`open_link`], [`printing`], [`system_bin`] and [`system_clipboard`].
//!
//! `main.rs` wires them to `eframe`: it starts the logger, reads the command line, starts the control server if asked, and opens the window
//! of `diacraft-ui-egui`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod args;
pub mod control_server;
pub mod dialogs;
pub mod failure;
pub mod fallback;
pub mod graphics;
pub mod logging;
pub mod marker;
pub mod open_link;
pub mod printing;
pub mod sentinel;
pub mod startup;
#[cfg(not(target_arch = "wasm32"))]
pub mod system_bin;
pub mod system_clipboard;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/apps/diacraft/test_support.rs"]
pub mod test_support;
