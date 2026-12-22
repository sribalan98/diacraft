//! Kani proofs of the prices of the memory a draw.io read holds (`held`, `slot`, `text_bytes`, `word`, `media`, `buffer`, `nodes`), each against the
//! law of the module's documentation, written here in 128-bit numbers, where nothing wraps: exact, saturated at `usize::MAX` and never wrapped, never
//! less than the bytes priced, and never less for more bytes. From `usize::MAX - 22` on, the rounding up of `word` would pass `usize::MAX`, so such a
//! length costs `usize::MAX`.
//!
//! **Not proved here:** `buffer` for a product of two free numbers (a second multiplier restated; the size is a type's at every call), and that
//! `nodes` of one cell more never costs less (two chains of 64-bit divisions by six run past 600 s, and so does the 32-bit form).

use std::mem::size_of;
use std::sync::Arc;

use diacraft_doc::{Media, Row, Section, TextPart};

use super::{LEAF, buffer, held, media, nodes, slot, text_bytes, word};

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ buffer

/// One harness for each size `buffer` is asked of (the reader's call sites): every capacity, and a larger one, of entries of `$size` bytes.
macro_rules! buffer_harness {
    ($name:ident, $size:expr) => {
        /// `buffer` of every capacity of entries of this size is nothing for none, else `held`'s law of the capacity times the size, saturated: never less than the bytes,
        /// and more room never costs less.
        #[kani::proof]
        fn $name() {
            const SIZE: usize = $size;
            let capacity: usize = kani::any();
            let more: usize = kani::any();
            let got = buffer(capacity, SIZE);
            if capacity == 0 {
                assert!(got == 0);
            } else {
                assert!(wide(got) == held_law(saturated(wide(capacity) * wide(SIZE))));
                assert!(wide(got) >= saturated(wide(capacity) * wide(SIZE) + 24));
            }
            if capacity <= more {
                assert!(got <= buffer(more, SIZE));
            }
            kani::cover!(got == usize::MAX, "a price that saturates");
            kani::cover!((capacity > 0) & (got < usize::MAX), "a price that fits");
        }
    };
}

buffer_harness!(a_list_of_sections_is_priced_by_its_capacity_and_grows_with_it, size_of::<Arc<Section>>());
buffer_harness!(a_list_of_rows_is_priced_by_its_capacity_and_grows_with_it, size_of::<Arc<Row>>());
buffer_harness!(a_list_of_text_parts_is_priced_by_its_capacity_and_grows_with_it, size_of::<TextPart>());

/// The largest `usize`, in the numbers the laws are written in.
const MAX: u128 = usize::MAX as u128;

/// The largest length a text or a slice has: `isize::MAX` bytes.
const LONGEST: usize = isize::MAX as usize;

/// `n` in the numbers the laws are written in, where a sum of a few `usize`s never wraps.
fn wide(n: usize) -> u128 {
    n as u128
}

/// A sum the price saturates: itself, or `usize::MAX` when it is more.
fn saturated(sum: u128) -> u128 {
    sum.min(MAX)
}

/// The law of `held`: the bytes, an eighth of them, a sixteenth of them and a block of 24.
fn held_law(n: u128) -> u128 {
    saturated(n + n / 8 + n / 16 + 24)
}

/// The law of `word`: the counts in front of an `Arc` (16 bytes) and the text, rounded up to a multiple of eight, priced as `held` prices it.
fn word_law(len: usize) -> u128 {
    let asked = (wide(len) + 16).div_ceil(8) * 8;
    held_law(asked)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ held, slot, text

/// `held` of **every** `n` is `n + n / 8 + n / 16 + 24`, saturated and never wrapped: never less than `n` and its block, and more bytes never cost less.
#[kani::proof]
fn held_is_the_bytes_their_shares_and_a_block_never_wrapped_and_grows_with_the_bytes() {
    let n: usize = kani::any();
    let m: usize = kani::any();
    let got = held(n);
    assert!(wide(got) == held_law(wide(n)));
    assert!(wide(got) >= saturated(wide(n) + 24));
    if n <= m {
        assert!(got <= held(m));
    }
    kani::cover!(got == usize::MAX, "a price that saturates");
    kani::cover!((got < usize::MAX) & (n > usize::MAX / 2), "a large price that fits");
}

/// `slot` of **every** `n` is `n + n / 8 + n / 16`, saturated and never wrapped: never less than `n`, and more bytes never cost less.
#[kani::proof]
fn slot_is_the_bytes_and_their_shares_never_wrapped_and_grows_with_the_bytes() {
    let n: usize = kani::any();
    let m: usize = kani::any();
    let got = slot(n);
    assert!(wide(got) == saturated(wide(n) + wide(n) / 8 + wide(n) / 16));
    assert!(got >= n);
    if n <= m {
        assert!(got <= slot(m));
    }
    kani::cover!(got == usize::MAX, "a price that saturates");
    kani::cover!(got == 0, "nothing for nothing");
}

/// `text_bytes` of **every** `n` is `held`'s law of `n`: never less than the text and its block, and a longer text never costs less.
#[kani::proof]
fn the_price_of_a_text_is_held_of_its_bytes_and_grows_with_them() {
    let n: usize = kani::any();
    let m: usize = kani::any();
    let got = text_bytes(n);
    assert!(wide(got) == held_law(wide(n)));
    assert!(wide(got) >= saturated(wide(n) + 24));
    if n <= m {
        assert!(got <= text_bytes(m));
    }
    kani::cover!(got == 24, "an empty text is its block");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ word, media

/// `word` of every length up to `isize::MAX` is the law of an `Arc<str>`: the counts and the text rounded up to eight, priced as `held` prices it; never less than the
/// counts and the text, and a longer text never costs less.
#[kani::proof]
fn a_word_is_its_counts_and_text_rounded_to_eight_and_grows_with_the_text() {
    let len: usize = kani::any();
    let longer: usize = kani::any();
    kani::assume(len <= LONGEST);
    kani::assume(longer <= LONGEST);
    let got = word(len);
    assert!(wide(got) == word_law(len));
    assert!(wide(got) >= wide(len) + 16 + 24);
    if len <= longer {
        assert!(got <= word(longer));
    }
    kani::cover!((word(len) == word(len.saturating_add(1))) & (len > 0), "two lengths in one block of eight");
    kani::cover!(len == LONGEST, "the longest text");
}

/// `media` of every length up to `isize::MAX` is the picture's bytes as a word, its record behind an `Arc` and the record's two names, saturated: never less than the
/// bytes, and a larger picture never costs less.
#[kani::proof]
fn a_picture_is_its_bytes_its_record_and_two_names_and_grows_with_its_bytes() {
    let len: usize = kani::any();
    let larger: usize = kani::any();
    kani::assume(len <= LONGEST);
    kani::assume(larger <= LONGEST);
    let got = media(len);
    assert!(wide(got) == saturated(word_law(len) + held_law(16 + wide(size_of::<Media>())) + 2 * word_law(32)));
    assert!(wide(got) >= wide(len) + 16);
    if len <= larger {
        assert!(got <= media(larger));
    }
    kani::cover!(len == 0, "an empty picture");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ nodes

/// `nodes` of **every** number of cells: nothing for none, one leaf for one to eleven, and past eleven at least a leaf for every six cells; never wrapped.
#[kani::proof]
#[kani::unwind(27)]
fn a_map_of_cells_is_charged_one_leaf_up_to_eleven_and_a_leaf_for_each_six_after() {
    let n: usize = kani::any();
    let got = nodes(n);
    if n == 0 {
        assert!(got == 0);
    } else if n <= 11 {
        assert!(got == held(LEAF));
    } else {
        assert!(wide(got) >= saturated(wide(n / 6) * wide(held(LEAF))));
        assert!(got > held(LEAF));
    }
    kani::cover!(n == usize::MAX, "the most cells");
    kani::cover!(got == usize::MAX, "a price that saturates");
}

/// `word` of **every** `usize` is never less than the counts and the text it prices.
#[kani::proof]
fn a_word_of_any_length_is_never_less_than_its_text() {
    let len: usize = kani::any();
    let got = word(len);
    assert!(wide(got) >= saturated(wide(len) + 16));
}
