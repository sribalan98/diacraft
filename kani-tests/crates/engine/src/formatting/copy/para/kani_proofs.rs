//! Kani harness for the side a paragraph's lines stand on in a copy of label text ([`Para::side`]).

use super::*;

/// Every alignment, for a pick by a symbolic place.
const ALIGNS: [Align; 5] = [Align::Left, Align::Center, Align::Right, Align::Justify, Align::Distributed];

/// [`Para::side`], for **every** alignment and direction: a paragraph that reads left to right stands as aligned; one that reads right to left swaps left and right and
/// keeps the rest; so taking the side twice in one direction gives the alignment back.
#[kani::proof]
fn the_side_swaps_left_and_right_only_right_to_left_and_twice_is_the_alignment() {
    let at: usize = kani::any();
    kani::assume(at < ALIGNS.len());
    let align = ALIGNS[at];
    let rtl: bool = kani::any();
    let side = Para { align, rtl, pieces: Vec::new() }.side();
    let twice = Para { align: side, rtl, pieces: Vec::new() }.side();
    assert!(twice == align);
    if !rtl || !matches!(align, Align::Left | Align::Right) {
        assert!(side == align);
    } else {
        assert!(side != align);
    }
    kani::cover!(rtl & (align == Align::Left) & (side == Align::Right), "the start of a right-to-left line is its right");
    kani::cover!(rtl & (align == Align::Center) & (side == Align::Center), "a centred right-to-left line stays centred");
}
