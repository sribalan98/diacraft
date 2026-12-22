//! What the geometry crate's tests read that the program does not: the section and row a `Geometry` reference names.

use crate::rules::{ROW_NUMBER_OVER_IX, geometry_section_ix};

/// The section `IX` and the row `IX` a `Geometry<section>.<letter><row>` reference names. `Geometry2.X4` is section
/// `IX` 1, row `IX` 4. `None` for a number that no `IX` has (`Geometry0`, which would be `IX` -1).
pub fn geometry_reference(section_number: u32, row_number: u32) -> Option<(u32, u32)> {
    Some((geometry_section_ix(section_number)?, row_number.checked_sub(ROW_NUMBER_OVER_IX)?))
}
