//! Integration tests for `diacraft-ui-egui`: one test binary, a module per area. The window is driven
//! frame by frame with `egui_kittest`, so nothing here needs a display or a graphics adapter.
#![expect(clippy::module_inception, reason = "a test module may share its area's name")]
// A failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "egui lays out in f32 points and u8 colour channels: drawing units, list indexes and counts the window bounds become points, pixels and channels"
)]
#![forbid(unsafe_code)]

mod app;
mod backstage;
mod canvas;
mod commands;
mod dialogs;
mod edit;
/// The metafiles, composed in code by the metafile crate's own tests.
#[expect(dead_code, reason = "this crate's tests use a few of the builders")]
#[path = "../../metafile/it/build.rs"]
mod emf_build;
mod features;
mod files;
mod help;
mod host;
mod insert;
mod panes;
mod ribbon;
mod sheet;
mod stencils;
mod support;
mod window;
