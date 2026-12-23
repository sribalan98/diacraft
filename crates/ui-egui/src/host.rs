//! What the platform gives the window: assets, files, pages, preferences, stencils, the system clipboard and bin, My Shapes and the control channel.

pub mod control;
pub mod prefs_host;
pub mod system_bin;
pub mod system_clipboard;

pub(crate) mod asset_host;
pub(crate) mod file_host;
pub(crate) mod my_shapes_host;
pub(crate) mod page_host;
pub(crate) mod stencil_host;
