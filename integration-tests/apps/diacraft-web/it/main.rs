//! Integration tests for the web app's parts that do not need a browser: the page, the messages, the window the
//! shell makes and the files `trunk` reads. The browser shell itself (`src/web.rs`) is compiled by
//! `cargo xtask wasm`; running it in a browser is not tested here.
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts, sizes and byte values"
)]

mod canvas_size;
mod clipboard;
mod deep_files;
mod files_turns;
mod fonts;
mod glyphs;
mod html;
mod loading;
mod manifest;
mod my_shapes;
mod native;
mod page;
mod prefs;
mod scenejson;
mod stencils;
mod storage_words;
mod trunk;

use std::path::PathBuf;

use diacraft_testkit::sources::{module_sources, module_text};

/// A file of the web app's folder, by its path from there.
pub fn app_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

/// The text of a file of the web app's folder.
pub fn read(rel: &str) -> String {
    std::fs::read_to_string(app_path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The sources of the module at `rel` (a path from the web app's folder, without `.rs`: its file and the folder beside it), joined.
pub fn module(rel: &str) -> String {
    module_text(&app_path(rel), 1)
}

/// Every Rust source of the web app, each with its path.
pub fn web_sources() -> Vec<(PathBuf, String)> {
    module_sources(&app_path("src"), 15)
}
