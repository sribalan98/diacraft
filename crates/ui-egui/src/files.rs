//! Files from the window: opening, saving and exporting a drawing, the file dialogs, dropped files, links that open files, and AutoRecover.

pub mod kinds;

pub(crate) mod chooser;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod document_opens;
pub(crate) mod drop_files;
pub(crate) mod export;
pub(crate) mod file_dialog;
pub(crate) mod file_open;
pub(crate) mod link_open;
mod note_card;
pub(crate) mod open_note;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod recovery;
mod replaced_drawing;
pub(crate) mod save;
pub(crate) mod save_kinds;
pub(crate) mod save_note;
pub(crate) mod web_export;
