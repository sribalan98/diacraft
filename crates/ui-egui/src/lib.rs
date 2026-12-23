//! The DiaCraft egui interface: the window and the control channel's side of it.
//!
//! [`DiacraftApp`] is an `eframe::App` that owns a [`diacraft_engine::Session`] and changes the document only by running commands
//! (`DiacraftApp::execute`); colours come from [`theme::Tokens`] and nowhere else. The window's parts
//! are the [`ribbon`], the Shapes window, the drawing area ([`canvas`]), the status bar and the File view, with
//! what the window remembers in [`state`] and the commands that change it in [`commands`]. The control channel's transport is the
//! desktop app's (`docs/control-protocol.md`): this crate takes a [`ControlInbox`] and answers each [`ControlRequest`] on the frame
//! thread ([`control`]). Nothing here depends on a windowing backend, so the crate builds for the web, where the control channel and
//! screenshots are never used.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "egui lays out in f32 points and u8 colour channels: drawing units, list indexes and counts the window bounds become points, pixels and channels"
)]

pub mod canvas;
pub mod clipboard;
pub mod commands;
pub mod edit;
pub mod ribbon;
pub mod state;
pub mod stencils;

mod app;
mod arrange;
mod backstage;
pub(crate) mod dialogs;
pub(crate) mod features;
pub(crate) mod files;
mod help;
#[cfg(not(test))]
mod hold;
pub(crate) mod host;
pub(crate) mod insert;
mod painter;
mod panes;
mod sheet;
#[cfg(not(any(test, feature = "test-support")))]
mod test_support;
mod tile_pictures;
pub(crate) mod window;

pub use app::{DiacraftApp, Element, Probe, Stage, WindowButton, WindowButtons};
pub use backstage::new_page;
pub use backstage::print;
pub use backstage::print::{Destination, Duplex, PrintCancel, PrintJob, PrintService, PrinterInfo};
pub use backstage::recent_menu;
pub use backstage::sample_page;
pub use backstage::template_art;
pub use backstage::template_previews;
pub use canvas::preview_worker::PreviewHold;
pub use canvas::render_worker;
pub use canvas::snap_reader;
pub use commands::shortcuts;
pub use dialogs::layers as layers_dialog;
pub use dialogs::ruler_grid as ruler_grid_dialog;
pub use dialogs::snap as snap_dialog;
pub use features::data::file::DataPickers;
pub use features::format;
pub use features::operations;
#[cfg(not(target_arch = "wasm32"))]
pub use files::document_opens::DocumentOpens;
pub use files::drop_files::MAX_DROP_FILES;
pub use files::export::ExportPicker;
pub use files::file_dialog::FileDialog;
pub use files::file_open::{FilePicker, refusal_text};
pub use files::kinds;
pub use files::link_open::{ActivationTokens, OpenError, UrlOpener};
pub use files::save_kinds::{SaveKind, SavePicker, SaveRequest};
pub use files::web_export::{FileOpener, PagesToPublish, WebPageOptions};
pub use help::{DIALOGS, Dialog, Need, places_there as help_places_there, places_to_cover as help_places_to_cover};
pub use host::asset_host::{Asset, AssetHost, Bytes, DictionaryFile, EnglishDictionaries, Fetch};
pub use host::control;
pub use host::control::{ControlInbox, ControlReply, ControlRequest, Ticket};
pub use host::file_host::{Delivered, DroppedFile, FileHost, Want, place};
pub use host::page_host::{ALT_KEYS_SAFE, Browser, Offer, PageHost, WindowKind, alt_keys_safe_in, browser_of};
pub use host::prefs_host;
pub use host::stencil_host::{MOST_AT_ONCE, StencilFetch, StencilHost};
pub use host::system_bin;
pub use host::system_bin::SystemBin;
pub use host::system_clipboard;
pub use host::system_clipboard::SystemClipboard;
pub use panes::{Branch, Pane, Space};
pub use state::{CanvasReport, PictureReport};
pub use stencils::stencil_files;
pub use stencils::tile_ends;
pub use test_support::work;
pub use window::branding;
pub use window::clock;
pub use window::font_list;
pub use window::fonts;
pub use window::icon_image;
pub use window::icons;
pub use window::launch::start_session;
pub use window::licenses;
pub use window::notice;
pub use window::splash;
pub use window::status_menu;
pub use window::theme;
pub use window::window_settings;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/ui-egui/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/ui-egui/src/lib/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/lib/hold.rs"]
mod hold;
