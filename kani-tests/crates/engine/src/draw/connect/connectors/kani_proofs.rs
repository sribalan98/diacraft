//! Kani harnesses of the glue that a `Connect` row's `ToPart` names.

use super::{EndGlue, glue_of_part};

/// Decode every `ToPart` against the wire values. Re-encoding each returned point index must fit and recover the original part.
#[kani::proof]
fn glue_part_preserves_the_shape_and_point_index() {
    let shape: u32 = kani::any();
    let part: u32 = kani::any();
    match glue_of_part(shape, part) {
        Some(EndGlue::Whole { shape: target }) => {
            assert!(part == 3 && target == shape);
        }
        Some(EndGlue::Point { shape: target, index }) => {
            assert!(target == shape);
            assert!(index.checked_add(100) == Some(part));
        }
        None => {
            assert!(part < 100 && part != 3);
        }
    }
    kani::cover!(part == 3, "whole shape");
    kani::cover!(part == 99, "last part below the point range");
    kani::cover!(part == 100, "first point");
    kani::cover!(part == u32::MAX, "largest representable point part");
}
