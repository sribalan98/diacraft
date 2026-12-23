//! Kani harnesses of the colours Color by Value offers and shows (hues 45 degrees apart, then each round the middle of every gap).
//! Each harness says its law; what is not proved is the last section of this file.
//!
//! Called: `offered_hue(usize) -> f64`, `offered(usize) -> (Rgb, Rgb)` and [`MAX_ASSIGNMENTS`].

use super::{MAX_ASSIGNMENTS, offered, offered_hue};

/// [`offered_hue`]: for every row from 1 to [`MAX_ASSIGNMENTS`], the hue is exactly 45 degrees times its place for rows 1 to 8, and for row
/// `8 * 2^k + x + 1` (round `k`, place `x` in it) exactly `45 * (2x + 1) / 2^(k + 1)`: row 9 is 22.5, row 17 is 11.25 and row 33 is 5.625.
#[kani::proof]
#[kani::unwind(64)]
fn the_hues_step_by_45_degrees_and_then_by_halves_up_to_row_256() {
    let n: usize = kani::any();
    kani::assume((1..=MAX_ASSIGNMENTS).contains(&n));
    let at = n - 1;
    let want = if at < 8 {
        45.0 * at as f64
    } else {
        // Round `k` holds the rows from `8 * 2^k` to `16 * 2^k` (from 0); `x` is the place in it.
        let k = usize::BITS - 1 - at.leading_zeros() - 3;
        let x = at - (8 << k);
        (45 * (2 * x + 1)) as f64 / f64::from(2_u32 << k)
    };
    assert!(offered_hue(n) == want);
    assert!((offered_hue(9) == 22.5) & (offered_hue(17) == 11.25) & (offered_hue(33) == 5.625));
    kani::cover!(n == 8, "the last of the first eight");
    kani::cover!(n == 16, "the last of the second round");
    kani::cover!(n == MAX_ASSIGNMENTS, "the last row of a table");
}

/// [`offered_hue`]: two different rows from 1 to [`MAX_ASSIGNMENTS`] have different hues.
#[kani::proof]
#[kani::unwind(64)]
fn no_two_rows_up_to_256_share_a_hue() {
    let (n, m): (usize, usize) = (kani::any(), kani::any());
    kani::assume((1 <= n) & (n < m) & (m <= MAX_ASSIGNMENTS));
    assert!(offered_hue(n) != offered_hue(m));
    kani::cover!((n == 1) & (m == 9), "the first two rounds");
}

/// [`offered_hue`]: the hue is at least 0 and below 360 for every row below 2^53. From row 2^53 on, the place in a round does not fit the 53 bits of
/// an `f64` and rounds up to the end of the round, so a hue of 360 is given as 0, which is shown as 360 would be; the callers ask for rows 1 to 257.
#[kani::proof]
#[kani::unwind(64)]
fn a_row_before_2_to_the_53_has_a_hue_from_0_up_to_360() {
    let n: usize = kani::any();
    kani::assume(n < 1 << 53);
    let hue = offered_hue(n);
    assert!((hue >= 0.0) & (hue < 360.0));
    kani::cover!(n == (1 << 53) - 1, "the last row before 2^53");
    kani::cover!(n == 0, "row 0, which is row 1");
}

/// The hue is from 0 up to 360 for every `usize`.
#[kani::proof]
#[kani::unwind(64)]
fn every_row_has_a_hue_from_0_up_to_360() {
    let n: usize = kani::any();
    let hue = offered_hue(n);
    assert!((hue >= 0.0) & (hue < 360.0));
}

/// [`offered`]: for every `usize`.
#[kani::proof]
#[kani::unwind(64)]
fn any_row_is_offered_without_a_panic() {
    let n: usize = kani::any();
    let (base, seen) = offered(n);
    kani::cover!(n == usize::MAX, "the last usize");
    kani::cover!((base.0 > 0) & (seen.1 == 0), "some row");
}

// --- Not proved here ---

// **Not proved here:** that a colour shown has its largest channel 253 and its smallest 0, and that the base of each row has channels of 191 or 192
// and 63 or 64 ([`shown`], [`offered`]). Both go through `hue_channels`, which takes the remainder of two `f64`s, and Kani 0.68 over-approximates a
// float remainder, so no law of its value can be proved. The unit tests walk every row of the generator. An exact binary64 model finds both laws true
// for every row from 1 to 256.
//
// **Proved but not kept:** that [`shown`] never panics for any `r`, `g` and `b` and shows a grey as itself, with [`offered`] stubbed by any two
// colours: 245 s, and 222 s with `diacraft_color::Rgba::to_hsl` stubbed too (the lookup over 256 rows is the cost), both over the 200 s a harness is
// kept at (`cargo xtask kani` gives each 300 s at `-j 4`). By reading, every step of `shown` is total: `max`, `min`, `abs_diff`, a bounded `find`,
// `to_hsl` (divisions by numbers that are not 0 for a colour that is not grey), saturating casts and `clamp`.
//
// **Out of reach:** that [`theme_of_rgb`] reads `Theme(RGB(r, g, b))` back as its numbers: ` Theme(RGB(d, e, f)) ` with each letter in either case
// and three digits any ran past 600 s, and with the letters as written and only the digits any again past 600 s (symbolic bytes through
// `to_ascii_lowercase`, `split`, `trim` and `parse::<u8>`). By reading, every step is total (`trim`, `strip_prefix`, `strip_suffix`, `split`, `?`),
// and the unit test reads both forms back.
//
// **Out of reach:** that [`open_range_formula`] gives one of four formulas, the fourth from place 3 on. Over any `usize` place CBMC ran out
// of memory (20 GB), and over places 0 to 4 and the last `usize` as constants it ran past 600 s: `format!` is the cost. By reading, the match gives
// one of four texts and its last arm takes every place from 3 on; the unit test checks places 0 to 4.
