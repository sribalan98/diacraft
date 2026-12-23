use super::{FILLED, SHARED_WITH_BLOCKS};

/// The bytes the Blocks listing's hook data takes in the program.
pub(in crate::stencil::hooks) fn table_bytes() -> usize {
    size_of_val(&SHARED_WITH_BLOCKS) + size_of_val(&FILLED) + SHARED_WITH_BLOCKS.iter().chain(FILLED.iter()).map(|id| id.len()).sum::<usize>()
}
