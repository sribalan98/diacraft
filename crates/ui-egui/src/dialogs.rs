//! The window's dialogs that belong to no one feature: find, zoom, snap, layers, protection, page setup, reports, shape data and the like.

pub mod layers;
pub mod ruler_grid;
pub mod snap;

pub(crate) mod ask;
pub(crate) mod behavior;
pub(crate) mod colors;
pub(crate) mod data_set;
pub(crate) mod date_picker;
pub(crate) mod drop;
pub(crate) mod find;
pub(crate) mod garden;
pub(crate) mod operations;
pub(crate) mod page_chooser;
pub(crate) mod page_setup;
pub(crate) mod paste_hyperlink;
pub(crate) mod paste_special;
pub(crate) mod protection;
pub(crate) mod reports;
pub(crate) mod reports_run;
pub(crate) mod schedule;
pub(crate) mod select_by_type;
pub(crate) mod shape_data;
pub(crate) mod text;
pub(crate) mod theme_colours;
pub(crate) mod zoom;
