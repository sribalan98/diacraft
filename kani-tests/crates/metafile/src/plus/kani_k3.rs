//! Kani proof of the EMF+ reader's `merge_positions`, for **every** list of up to four code units and every count of up to four positions: it reads
//! nothing past either list and keeps the position of the first unit of each character the standard library's decoder makes of the units (the second
//! of a surrogate pair is dropped), then one for each position past the units. When there are as many positions as units, as in the reader, there
//! is exactly one position per character. The positions are distinct values that tell which was kept: the code only copies them.

use super::merge_positions;
use crate::kani_proofs::{MOST_UNITS, char_starts};

/// Positions that tell which one was kept: each holds its own place twice over.
const POSITIONS: [[f64; 2]; MOST_UNITS] = [[0.0, 0.5], [1.0, 1.5], [2.0, 2.5], [3.0, 3.5]];

#[kani::proof]
#[kani::unwind(6)]
fn each_character_keeps_the_position_of_its_first_unit_and_a_surrogate_pair_one_position() {
    let all: [u16; MOST_UNITS] = kani::any();
    let units = &all[..kani::any_where(|n: &usize| *n <= MOST_UNITS)];
    let positions = kani::any_where(|n: &usize| *n <= MOST_UNITS);
    let out = merge_positions(units, &POSITIONS[..positions]);
    let (starts, pairs, count) = char_starts(units, positions);
    assert!(out.len() == count);
    for (j, got) in out.iter().enumerate() {
        let want = POSITIONS[starts[j]];
        assert!(got[0].to_bits() == want[0].to_bits());
        assert!(got[1].to_bits() == want[1].to_bits());
    }
    if positions == units.len() {
        assert!(out.len() == char::decode_utf16(units.iter().copied()).count());
    }
    kani::cover!(pairs[..count].contains(&true) & (out.len() < positions), "a surrogate pair");
    kani::cover!(positions < units.len(), "fewer positions than units");
    kani::cover!(positions > units.len(), "more positions than units");
}
