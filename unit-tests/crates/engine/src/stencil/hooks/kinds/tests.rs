use super::Kind;

/// The bytes the notation kinds take in the program: one record for each handler of the menus, its words and rows being the program's text.
pub(in crate::stencil::hooks) const RECORD_BYTES: usize = size_of::<Kind>();
