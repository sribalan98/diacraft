use super::WIDTH_HANDLES;

/// The width handle table of the hooks, for the tests that compare it with the family's facts.
pub(in crate::stencil::hooks) fn table() -> &'static [(&'static str, u8, u8)] {
    &WIDTH_HANDLES
}

/// The bytes the roads' hook data takes in the program.
pub(in crate::stencil::hooks) fn table_bytes() -> usize {
    size_of_val(&WIDTH_HANDLES) + WIDTH_HANDLES.iter().map(|(id, ..)| id.len()).sum::<usize>()
}
