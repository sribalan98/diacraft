//! DiaCraft in the browser.
//!
//! Runs the same `DiacraftApp` as the desktop app, through eframe's web runner. `cargo xtask site --web` builds it with trunk into the app's
//! own site (`docs/web-app.md`), and `cargo xtask wasm`, a step of every `cargo xtask ci`, checks that it compiles for `wasm32-unknown-unknown`.
//!
//! It has no control channel (a browser cannot listen on a socket), no log file (the console is the log), no window frame (the page is the
//! window), no threads and no printer (the Print view saves a PDF); files are chosen, dropped and downloaded through the page. WebAssembly
//! aborts on a panic, so this program has no `unwrap`, `expect` or indexing, and what goes wrong at the start (no canvas on the page, no
//! graphics) is shown on the page.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "pixel sizes are clamped and reported byte counts are bounded"
)]

#[cfg(target_arch = "wasm32")]
fn main() {
    diacraft_browser::start();
}

/// Not meant to run on the desktop: says so and fails, the way a program does that cannot do what it was asked.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use std::io::Write;

    // Not `eprintln!`, which panics when the stream is closed; there is nobody left to tell then.
    let _ = std::io::stderr().write_all(b"diacraft-web only runs in the browser: build it with `trunk build --release` in apps/diacraft-web\n");
    std::process::ExitCode::FAILURE
}
