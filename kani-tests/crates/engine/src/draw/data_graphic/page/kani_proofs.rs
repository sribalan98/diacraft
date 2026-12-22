//! Kani harnesses of how a host's `USE` names its definition by `UniqueID`. The harness says its law; what is not proved is the last section of this
//! file.
//!
//! Called: `is_braced_guid`.

use super::is_braced_guid;

const BRACED: &str = "{{0F1E2D3C-4B5A-6978-8796-a5b4c3d2e1f0}}";

/// Of any part of a `UniqueID` in two pairs of braces, only the one in one pair is one.
#[kani::proof]
#[kani::unwind(42)]
fn only_the_whole_braced_guid_of_a_text_is_one() {
    let (from, to): (usize, usize) = (kani::any(), kani::any());
    kani::assume(from <= to && to <= BRACED.len());
    let Some(text) = BRACED.get(from..to) else { return };
    assert_eq!(is_braced_guid(text), from == 1 && to == 39);
    kani::cover!((from == 1) & (to == 39), "the one in one pair");
    kani::cover!((from == 0) & (to == 38), "two braces at the start");
}

// --- Not proved here ---

// **Not proved here:**
// * that one character of a braced `UniqueID` changed to any byte leaves one exactly when the character is a brace at the ends, a hyphen at a place
//   of the hyphens and a hexadecimal digit elsewhere: past 600 s with the place symbolic over all 38, and past 600 s at a fixed place too (the
//   38-byte text is checked as UTF-8 and walked character by character with one symbolic byte). Its unit test
//   `a_unique_id_in_braces_is_told_from_any_other_text` holds examples;
// * that two ids that differ only in the case of letters give one key, which has no capital letter (`guid_key`): proved over five symbolic characters
//   in 293 s and over four in 353 s, too near or past the 300 s `cargo xtask kani` gives a harness, so not kept. The same unit test holds an example.
