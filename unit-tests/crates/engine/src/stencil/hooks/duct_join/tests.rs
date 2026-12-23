use super::DUCTS;

/// The bytes the ducts' hook data takes in the program.
pub(in crate::stencil::hooks) fn table_bytes() -> usize {
    size_of_val(&DUCTS) + DUCTS.iter().map(|(id, rows)| id.len() + size_of_val(*rows)).sum::<usize>()
}
