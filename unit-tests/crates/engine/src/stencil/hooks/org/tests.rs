use super::{Kind, SERIES};

/// The bytes the org chart's hook data takes in the program.
pub(in crate::stencil::hooks) const TABLE_BYTES: usize = size_of_val(&SERIES) + size_of_val(&Kind::ALL);
