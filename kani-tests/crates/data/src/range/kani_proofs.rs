//! The letters of a column (`letters`) and the reading of a cell's address (`Address::parse`), over the columns of a worksheet, 1 to 16,384
//! (`A` to `XFD`). The two halves of their round trip are proved apart: a column's letters count up to that column, and typed letters read as the column
//! they count up to. Letters of one to three capitals count up to distinct columns (each is a numeral of bijective base 26), so a column reads back from its
//! letters as itself, and the letters of a column read are the typed ones in capitals.
//!
//! **Not proved here:** the round trip in one harness, either way (out of memory at 20 GB); rows past 1; and `typed` and `named_area`, which split symbolic
//! text (out of Kani's reach). The unit tests hold them.
use super::*;

macro_rules! letters_count_up_to_their_column {
    ($($name:ident: $first:literal to $last:literal, $n:literal, unwind $unwind:literal;)*) => {
        $(
            /// For **every** column from the first to the last of this many letters: its letters are that many capitals, and they count up to that column. The three
            /// harnesses together hold every column of a worksheet, 1 to 16,384: one letter up to `Z`, 26, two up to `ZZ`, 702, and three up to `XFD`. Every loop
            /// runs once for each letter, and the unwind is that and the look that ends it. (One harness over all of them took 15 GB.)
            #[kani::proof]
            #[kani::unwind($unwind)]
            fn $name() {
                // Sixteen bits hold every column of a worksheet, and leave the solver a division of small numbers.
                let col = usize::from(kani::any::<u16>());
                kani::assume(($first..=$last).contains(&col));
                let text = letters(col);
                assert!(text.len() == $n);
                assert!(text.bytes().all(|b| b.is_ascii_uppercase()));
                assert!(count(text.as_bytes()) == col);
                kani::cover!(col == $first, "the first column of this many letters");
                kani::cover!(col == $last, "the last column of this many letters");
            }
        )*
    };
}

letters_count_up_to_their_column! {
    the_letter_of_every_column_up_to_z_counts_up_to_it: 1 to 26, 1, unwind 2;
    the_two_letters_of_every_column_up_to_zz_count_up_to_it: 27 to 702, 2, unwind 3;
    the_three_letters_of_every_column_up_to_xfd_count_up_to_it: 703 to 16_384, 3, unwind 4;
}

/// The column one to three ASCII letters count up to: `A` is 1, `Z` 26, `AA` 27, in either case.
pub(super) fn count(letters: &[u8]) -> usize {
    letters.iter().fold(0, |v, &b| v * 26 + usize::from(b.to_ascii_uppercase() - b'A') + 1)
}
