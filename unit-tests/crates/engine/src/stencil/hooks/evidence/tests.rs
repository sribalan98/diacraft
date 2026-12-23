use super::MEASURING;

/// The bytes the evidence markers' hook data takes in the program.
pub(in crate::stencil::hooks) fn table_bytes() -> usize {
    size_of_val(&MEASURING) + MEASURING.iter().map(|id| id.len()).sum::<usize>()
}
