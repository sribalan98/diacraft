//! Kani proof harnesses of the presentation writer, run with `cargo xtask kani` (`docs/proofs.md`, "Run them"). Here: the numbers of the slides. Beside the code they prove:
//! `slide/kani_proofs.rs` (where a picture sits and the size of a title) and `properties/kani_proofs.rs` (a number that is whole).
//!
//! **Not proved:** that a picture's sides keep the page's proportions within one EMU (the harness would need the code's own product); `nearest` is proved to be within half of what it is
//! given, and the unit tests hold the six page sizes. The forms of a date (`dates`) are walks of a text, which the table of the unit tests holds.

use super::MAX_SLIDES;
use crate::xml::{slide_id, slide_relationship};

/// Every slide of a deck has an `id` from 256 and below 2,147,483,648 and a relationship after the three that come first, and no two slides share either.
#[kani::proof]
fn the_slides_of_a_deck_have_numbers_of_their_own_in_the_range_of_the_standard() {
    let (one, other): (usize, usize) = (kani::any(), kani::any());
    kani::assume((1..=MAX_SLIDES).contains(&one) && (1..=MAX_SLIDES).contains(&other) && one != other);
    let id = slide_id(one);
    assert!((256..2_147_483_648).contains(&id));
    assert!(slide_relationship(one) > 3);
    assert!(id != slide_id(other) && slide_relationship(one) != slide_relationship(other));
    kani::cover!(one == 1 && id == 256, "the first slide");
    kani::cover!(one == MAX_SLIDES, "the last slide");
}
