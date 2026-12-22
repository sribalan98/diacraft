//! What the window's tests and the apps' tests use that the program does not: a window built for a test, what the window tells the tests of
//! what it drew, and what the tests ask of its dialogs and its drawing area without reading anything private. Behind the `test-support`
//! feature, which the tests turn on; the program compiles the stand-in (`crates/ui-egui/src/test_support.rs`), whose hooks do nothing.

#[path = "test_support/app.rs"]
pub mod app;
#[path = "test_support/backstage.rs"]
pub mod backstage;
#[path = "test_support/canvas.rs"]
pub mod canvas;
#[path = "test_support/dialogs.rs"]
pub mod dialogs;
#[path = "test_support/edit.rs"]
pub mod edit;
#[path = "test_support/features.rs"]
pub mod features;
#[path = "test_support/files.rs"]
pub mod files;
#[path = "test_support/host.rs"]
pub mod host;
#[path = "test_support/panes.rs"]
pub mod panes;
#[path = "test_support/ribbon.rs"]
pub mod ribbon;
#[path = "test_support/stencils.rs"]
pub mod stencils;
#[path = "test_support/window.rs"]
pub mod window;
#[path = "test_support/work.rs"]
pub mod work;
