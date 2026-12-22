use super::{LIVE, STENCILS};

/// The bytes the Drawing Aids' hook data takes in the program.
pub(in crate::stencil::hooks) fn table_bytes() -> usize {
    size_of_val(&STENCILS)
        + STENCILS.iter().map(|id| id.len()).sum::<usize>()
        + size_of_val(&LIVE)
        + LIVE.iter().map(|(id, _, f)| id.len() + f.len()).sum::<usize>()
}
