//! The writers: the clipboard's selection, whole files, inline stencils and labels as HTML.

pub mod file;
pub mod html;
pub mod selection;
pub mod stencil;

pub use selection::{Cell, MAX_CELLS, Point, Shape, WriteError, encode_component, number, share, style, write_model};
pub(crate) use selection::{escape, escaped_len};
