//! Kani harnesses for the numbers and names the effect commands write: [`held`], [`inches`], [`share_cell`] and [`radians`] of a number a call or a file gives, whether a
//! perspective writes a 3-D type ([`perspective_takes_type`]), and the tables of the bevels, materials and lights ([`bevel_type`], [`bevel_word`],
//! [`number_in`], [`word_in`]).
//!
//! The cell text of a number (`Value::from_number`) is written by the float formatter, out of the solver's reach, so the harnesses of [`inches`], [`share_cell`] and [`radians`] stub
//! [`New::number`] by a check of the number it is given. They also stub `f64::powi`, which Kani over-approximates, by the powers of ten [`rounded`] asks for: `powi` of 10 to
//! 6 and to 9 multiplies whole numbers below 2^53, so it is exact on every target and the model is the real value.

use super::*;

/// The harness of [`inches`] for one range `0..=$most` points: the inches it writes are a finite number from 0 to `$most / 72` (to the ninth place it is rounded to),
/// never -0, for **every** number of points.
macro_rules! inches_within {
    ($harness:ident, $check:ident, $most:expr) => {
        /// [`New::number`] for [`inches`] held to this range.
        fn $check(n: f64) -> New {
            assert!(n.is_finite() && n >= 0.0 && !n.is_sign_negative());
            assert!(n <= $most / 72.0 + 1.0e-9);
            kani::cover!(n >= $most / 72.0 - 1.0e-9, "the most, to the ninth place");
            kani::cover!((n > 0.0) & (n < 1.0e-6), "a size of a few billionths of an inch");
            New::Themed
        }

        #[kani::proof]
        #[kani::stub(f64::powi, power_of_ten)]
        #[kani::stub(crate::formatting::New::number, $check)]
        fn $harness() {
            let points: f64 = kani::any();
            let _ = inches(points, $most);
        }
    };
}

inches_within!(points_to_a_reflections_most_are_written_as_finite_inches_within_it, reflection_inches, REFLECTION_MAX_POINTS);
inches_within!(points_to_a_glows_most_are_written_as_finite_inches_within_it, glow_inches, GLOW_MAX_POINTS);
inches_within!(points_to_a_bevels_most_are_written_as_finite_inches_within_it, bevel_inches, BEVEL_MAX_POINTS);

/// The harness of [`radians`] for one range `0..=$most` degrees: the radians it writes are a finite number from 0 to `$most` in radians (to the ninth place it is
/// rounded to), never -0, for **every** number of degrees.
macro_rules! radians_within {
    ($harness:ident, $check:ident, $most:expr) => {
        /// [`New::number`] for [`radians`] held to this range.
        fn $check(n: f64) -> New {
            assert!(n.is_finite() && n >= 0.0 && !n.is_sign_negative());
            assert!(n <= $most.to_radians() + 1.0e-9);
            kani::cover!(n >= $most.to_radians() - 1.0e-9, "the most, to the ninth place");
            kani::cover!((n > 0.0) & (n < 1.0e-6), "an angle of a few billionths of a radian");
            New::Themed
        }

        #[kani::proof]
        #[kani::stub(crate::formatting::New::number, $check)]
        fn $harness() {
            let degrees: f64 = kani::any();
            let _ = radians(degrees, $most);
        }
    };
}

radians_within!(degrees_to_an_angles_most_are_written_as_finite_radians_within_it, angle_radians, ANGLE_MAX_DEGREES);
radians_within!(degrees_to_a_perspectives_most_are_written_as_finite_radians_within_it, perspective_radians, PERSPECTIVE_MAX_DEGREES);

/// The bevels' names in capitals, in [`BEVELS`]'s order: a word is matched in any case.
const BEVELS_IN_CAPITALS: [&str; 11] =
    ["NONE", "ROUND", "RELAXED_INSET", "CROSS", "SLANT", "ANGLE", "SOFT_ROUND", "CONVEX", "DIVOT", "RIBLET", "HARD_EDGE"];

/// [`held`], for **every** number and every finite range `from..=to` (`from` not above `to`, as every caller's constants are): a finite number within the range; the
/// number itself when it is finite and in the range; and what 0 is held to when it is no finite number.
#[kani::proof]
fn a_number_is_held_finite_within_its_range_and_one_that_is_no_number_counts_as_zero() {
    let (value, from, to): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(from.is_finite() && to.is_finite() && from <= to);
    let got = held(value, from, to);
    assert!(got.is_finite() && from <= got && got <= to);
    if value.is_finite() && from <= value && value <= to {
        assert!(got == value);
    }
    if !value.is_finite() {
        assert!(got == 0.0_f64.clamp(from, to));
    }
    kani::cover!((got == to) & (value > to), "a number past the range");
    kani::cover!((got == from) & (from > 0.0) & value.is_nan(), "a NaN in a range above 0 counts as its least");
}

/// `f64::powi` of 10 to the powers [`rounded`] is given here, exactly.
fn power_of_ten(base: f64, n: i32) -> f64 {
    assert!(base == 10.0 && (n == 6 || n == 9), "only the powers of ten the effects round to are modelled");
    if n == 6 { 1.0e6 } else { 1.0e9 }
}

/// [`New::number`] for [`share_cell`]: the share is a finite number from 0 to 1 that is not -0 (a cell would hold `-0`).
fn a_share(n: f64) -> New {
    assert!(n.is_finite() && (0.0..=1.0).contains(&n) && !n.is_sign_negative());
    kani::cover!(n == 1.0, "a share of the whole");
    kani::cover!((n > 0.0) & (n < 1.0), "a share between");
    New::Themed
}

/// [`share_cell`], for **every** percent: the share it writes is a finite number from 0 to 1, rounded to the sixth place, never -0 (see [`a_share`]).
#[kani::proof]
#[kani::stub(f64::powi, power_of_ten)]
#[kani::stub(crate::formatting::New::number, a_share)]
fn a_percent_is_written_as_a_finite_share_from_zero_to_one() {
    let percent: f64 = kani::any();
    let _ = share_cell(percent);
}

/// [`perspective_takes_type`], for **every** type: a perspective makes a shape of every type but 2 a perspective one, and a shape of type 2 is one already.
#[kani::proof]
fn a_perspective_writes_the_perspective_type_on_every_type_but_two() {
    let kind: i64 = kani::any();
    assert!(perspective_takes_type(kind) == (kind != 2));
}

/// The bevels' table ([`BEVELS`]): no two of its words alike in any case and no two of its numbers alike, so [`bevel_type`] and [`bevel_word`] are inverse on it; and
/// neither 8 nor 12, the two numbers no source names (Cutout and Round Convex), is in it, so no word gives either ([`bevel_type`] gives only the table's numbers).
#[kani::proof]
#[kani::unwind(16)]
fn the_bevels_table_has_no_two_words_or_numbers_alike_and_neither_eight_nor_twelve() {
    let (i, j): (usize, usize) = (kani::any(), kani::any());
    kani::assume(i < BEVELS.len() && j < BEVELS.len() && i != j);
    let ((word, number), (other_word, other_number)) = (BEVELS[i], BEVELS[j]);
    assert!(!word.eq_ignore_ascii_case(other_word));
    assert!(number != other_number);
    assert!(number != 8 && number != 12);
}

/// [`bevel_type`] and [`bevel_word`], for **every** bevel word of the table, in its case or in capitals, and every byte: a word gives its number and the number gives the
/// word back; a byte gives a word exactly when it is 0 to 11 and not 8, and that word gives the byte back.
#[kani::proof]
#[kani::unwind(16)]
fn a_bevel_word_and_its_number_give_each_other_and_eight_and_twelve_give_no_word() {
    let at: usize = kani::any();
    kani::assume(at < BEVELS.len());
    let (word, number) = BEVELS[at];
    let capitals: bool = kani::any();
    let asked = if capitals { BEVELS_IN_CAPITALS[at] } else { word };
    assert!(bevel_type(asked) == Some(number));
    assert!(bevel_word(number) == Some(word));
    let n: u8 = kani::any();
    let got = bevel_word(n);
    assert!(got.is_some() == (n <= 11 && n != 8));
    if let Some(w) = got {
        assert!(bevel_type(w) == Some(n));
    }
    kani::cover!(capitals & (number == 2), "RELAXED_INSET");
}

/// [`number_in`] and [`word_in`] on the materials' and the lights' lists, for **every** byte: a byte gives a word exactly when it is 1 to the list's length, and the word
/// gives the byte back, in its case or not; so the public `*_type` and `*_word` are inverse on each list.
#[kani::proof]
#[kani::unwind(20)]
fn a_material_or_a_light_and_its_number_give_each_other_and_none_outside_the_list() {
    let n: u8 = kani::any();
    let lights: bool = kani::any();
    let (got, length) = if lights { (lighting_word(n), LIGHTS.len()) } else { (material_word(n), MATERIALS.len()) };
    assert!(got.is_some() == (1..=length).contains(&usize::from(n)));
    if let Some(word) = got {
        let back = if lights { lighting_type(word) } else { material_type(word) };
        assert!(back == Some(n));
    }
    kani::cover!(lights & (n == 15), "the last light");
    kani::cover!(!lights & (n == 12) & got.is_none(), "one past the materials");
}

/// [`number_in`] and [`word_in`] on a list longer than a byte counts, for **every** byte: a word past the 255th has no number (never one that wrapped), and every byte from 1
/// gives a word.
#[kani::proof]
#[kani::unwind(260)]
fn a_word_past_the_255th_has_no_number_and_never_one_that_wrapped() {
    // Empty words between the first and the last two: each is passed over on its length alone, which keeps the 257 comparisons cheap.
    const LONG: [&str; 257] = {
        let mut words = [""; 257];
        words[0] = "a";
        words[255] = "b";
        words[256] = "c";
        words
    };
    assert!(number_in(&LONG, "b").is_none() && number_in(&LONG, "c").is_none());
    assert!(number_in(&LONG, "A") == Some(1));
    let n: u8 = kani::any();
    assert!(word_in(&LONG, n).is_some() == (n >= 1));
}
