//! The integration tests of `sheet`.

pub(crate) mod attrs;
pub(crate) mod bytes;
pub(crate) mod cell_text;
pub(crate) mod delta;
pub(crate) mod ext;
pub(crate) mod fuzz;
pub(crate) mod hostile;
pub(crate) mod lookahead;
pub(crate) mod namespaces;
pub(crate) mod patch_attrs;
pub(crate) mod patch_moved;
pub(crate) mod patchlist;
pub(crate) mod reading;
pub(crate) mod shared_read;
pub(crate) mod write;
