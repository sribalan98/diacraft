//! Kani proofs of the writer's shared number rules, beside them: rounding, a colour over another, padding, the frame's edge, the slots,
//! the units of a run of text and the whole-pixel edges of a text cell.
//!
//! Each law is stated from the classes of the operands where it can be, so that a harness adds no second circuit of what it checks.

use super::*;

/// `text_units` of **every** em whose `low`, the em over 240 rounded up, lies in a band: `d` from `low` to 2 × `low` + 2, a height from 49
/// to 240, and `h` × `d` within half a unit of the em. The search's loop runs `low` + 3 times at most. Bands of `low` past 40
/// are ten wide: a band of 41 to 100 runs past 600 s.
macro_rules! units_of_band {
    ($name:ident, $low:literal, $high:literal, $unwind:literal) => {
        #[kani::proof]
        #[kani::unwind($unwind)]
        fn $name() {
            let (low, em): (i32, i32) = (kani::any(), kani::any());
            kani::assume($low <= low && low <= $high);
            // `low` is the em over 240 rounded up.
            kani::assume(MAX_TEXT_HEIGHT * (low - 1) < em && em <= MAX_TEXT_HEIGHT * low);
            let (d, h) = text_units(em);
            assert!(low <= d && d <= 2 * low + 2);
            assert!(49 <= h && h <= MAX_TEXT_HEIGHT);
            assert!(2 * (h * d - em).abs() <= d);
            kani::cover!((h * d == em) & (d > low), "an exact size past the first divisor");
            kani::cover!(h * d != em, "a size no divisor makes exact");
        }
    };
}

units_of_band!(the_units_of_a_run_whose_low_is_2_to_10_are_within_half_a_unit_of_its_em, 2, 10, 14);
units_of_band!(the_units_of_a_run_whose_low_is_11_to_40_are_within_half_a_unit_of_its_em, 11, 40, 44);
units_of_band!(the_units_of_a_run_whose_low_is_41_to_50_are_within_half_a_unit_of_its_em, 41, 50, 54);
units_of_band!(the_units_of_a_run_whose_low_is_51_to_60_are_within_half_a_unit_of_its_em, 51, 60, 64);
units_of_band!(the_units_of_a_run_whose_low_is_61_to_70_are_within_half_a_unit_of_its_em, 61, 70, 74);
units_of_band!(the_units_of_a_run_whose_low_is_71_to_80_are_within_half_a_unit_of_its_em, 71, 80, 84);
units_of_band!(the_units_of_a_run_whose_low_is_81_to_90_are_within_half_a_unit_of_its_em, 81, 90, 94);
units_of_band!(the_units_of_a_run_whose_low_is_91_to_100_are_within_half_a_unit_of_its_em, 91, 100, 104);

/// The ends of an `i32` as floats: an edge past them stops at them.
const LEAST: f64 = -2_147_483_648.0;
const MOST: f64 = 2_147_483_647.0;

/// `round_within`, for **any** value and any limit that is a number: a whole number within a half of `v`, a half rounded away from zero,
/// within `limit` and an `i32`; `None` only for a value that is not finite or whose rounding passes `limit` or an `i32`.
#[kani::proof]
fn a_value_rounds_half_away_from_zero_within_its_limit_or_to_none() {
    let (v, limit): (f64, f64) = (kani::any(), kani::any());
    kani::assume(!limit.is_nan());
    let got = round_within(v, limit);
    match got {
        Some(r) => {
            let x = f64::from(r);
            assert!(v.is_finite());
            assert!(x.abs() <= limit);
            // `x` and `v` are within a half of each other, so their difference is exact.
            let miss = (x - v).abs();
            assert!(miss <= 0.5);
            if miss == 0.5 {
                assert!(x.abs() > v.abs());
            }
        }
        None => {
            // A rounding past `limit` or an `i32` is of a value within a half of it, and the sum rounds no lower than that whole number.
            assert!(!v.is_finite() || v.abs() + 0.5 > limit || v.abs() + 0.5 > MOST);
        }
    }
    kani::cover!(got.is_some_and(|r| f64::from(r) - v == -0.5), "a negative half rounded away from zero");
    kani::cover!(got.is_some_and(|r| f64::from(r) - v == 0.5), "a positive half rounded away from zero");
    kani::cover!(got.is_none() & v.is_finite() & (v.abs() < limit + 1.0), "a value whose rounding just passes its limit");
    kani::cover!(got.is_none() & v.is_finite() & (limit > 3.0e9), "a value past an i32 under a larger limit");
}

/// `over_channel`, for **every** channel, alpha and channel under (all 2^24): the nearest whole number to (a × c + (255 − a) × u) / 255
/// (no sum ends in a half), between `c` and `u`.
#[kani::proof]
fn a_channel_over_another_is_the_nearest_whole_number_to_the_mix_and_lies_between_them() {
    let (c, a, u): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let v = over_channel(c, a, u);
    let sum = u32::from(a) * u32::from(c) + (255 - u32::from(a)) * u32::from(u);
    let scaled = 255 * u32::from(v);
    assert!(scaled <= sum + 127 && sum <= scaled + 127);
    assert!(c.min(u) <= v && v <= c.max(u));
    kani::cover!((a == 0) & (c != u), "alpha 0 leaves what is under");
    kani::cover!((a == 255) & (c != u), "alpha 255 covers it");
    kani::cover!((c.min(u) < v) & (v < c.max(u)), "a mix strictly between");
}

/// `padded`, for **every** `usize`: a whole number of 4-byte words from `n` to `n` + 3 that fits a `u32`, or `None` exactly past
/// `u32::MAX` − 3.
#[kani::proof]
fn a_padded_size_is_the_next_whole_word_or_none_past_a_u32() {
    let n: usize = kani::any();
    let most = u32::MAX as usize;
    match padded(n) {
        Some(p) => {
            assert!(p & 3 == 0 && n <= p && p - n <= 3 && p <= most);
        }
        None => {
            assert!(n > most - 3);
        }
    }
    kani::cover!(padded(n) == Some(most - 3), "the largest padded size");
    kani::cover!(padded(n).is_none() & (n <= most), "a size within a u32 whose padding is not");
}

/// `frame_edge`, for **every** count of pixels: round(pixels × 2,540 / 96), a half rounded up (no count is negative), or `i32::MAX`
/// when that passes an `i32`.
#[kani::proof]
fn a_frame_edge_is_the_pixels_in_hundredths_of_a_millimetre_rounded_or_the_largest_i32() {
    let px: u32 = kani::any();
    let h = frame_edge(px);
    assert!(h >= 0);
    // Twice-sized numbers: 96 times the edge against the exact hundredths times 96, with the half added.
    let (t, h) = (u64::from(px) * 2540 + 48, h as u64);
    if h < i32::MAX as u64 {
        assert!(96 * h <= t && t < 96 * h + 96);
    } else {
        assert!(96 * h <= t);
    }
    kani::cover!(t == 96 * h, "a half rounded up");
    kani::cover!((h == i32::MAX as u64) & (t >= 96 * h + 96), "an edge past an i32");
}

/// `next_slot`, for **every** first slot and slot in use: the other of the two when the first is in use, else the first; never the
/// one in use while `first` + 1 fits.
#[kani::proof]
fn the_next_slot_is_the_other_of_the_two_of_its_kind() {
    let (first, current): (u32, Option<u32>) = (kani::any(), kani::any());
    let s = next_slot(first, current);
    if current == Some(first) {
        assert!(s == first.saturating_add(1));
        if first < u32::MAX {
            assert!(Some(s) != current);
        }
    } else {
        assert!(s == first);
    }
    kani::cover!(s != first, "the second slot");
    kani::cover!((current == Some(first.wrapping_add(1))) & (first < u32::MAX) & (s == first), "back to the first");
}

/// `text_units` of an em of 12 pt or less, or past 1,200 pt, for **every** such `i32`: one twip to a unit and the em itself.
#[kani::proof]
#[kani::unwind(4)]
fn a_run_of_twelve_points_or_less_or_past_twelve_hundred_is_written_in_twips() {
    let em: i32 = kani::any();
    kani::assume(em <= MAX_TEXT_HEIGHT || em > MAX_TEXT_HEIGHT * MAX_LOW_TWIPS_PER_UNIT);
    assert!(text_units(em) == (1, em));
    kani::cover!(em == i32::MIN, "the least em");
    kani::cover!(em == MAX_TEXT_HEIGHT * MAX_LOW_TWIPS_PER_UNIT + 1, "one twip past 1,200 pt");
}

/// `pixel_edge` by the floor (a left or top edge), for **every** float but the two infinities: 0 for a value that is not a number, the end
/// of an `i32` past it, and otherwise the floor of `v` or, within 10⁻⁹ below a whole number, that number.
#[kani::proof]
fn a_left_or_top_edge_is_the_floor_unless_within_a_billionth_below_a_whole_pixel() {
    let v: f64 = kani::any();
    // An infinite `v` makes `v - v.round()` not a number, which Kani's NaN check fails although the edge is right (a unit test pins it).
    kani::assume(!v.is_infinite());
    let r = pixel_edge(v, f64::floor);
    let x = f64::from(r);
    if v.is_nan() {
        assert!(r == 0);
    } else if v >= MOST {
        assert!(r == i32::MAX);
    } else if v < LEAST {
        assert!(r == i32::MIN);
    } else {
        // An integer less than 1 from `v` is its floor or its ceiling; the ceiling only within 10⁻⁹, the floor only further.
        assert!((x - v).abs() < 1.0);
        if x > v {
            assert!(x - v <= 1.0e-9);
        }
        if x < v {
            assert!((x + 1.0) - v > 1.0e-9);
        }
        kani::cover!(x > v, "a value just under a whole pixel taken to it");
        kani::cover!((x < v) & (v - x < 1.0e-6), "a value just over a whole pixel taken to it");
        kani::cover!((x < v) & ((x + 1.0) - v < 1.0e-6), "a value further under a whole pixel kept below it");
    }
    kani::cover!(v < LEAST, "a value past the least i32");
}

/// `pixel_edge` by the ceiling (a right or bottom edge), for **every** float but the two infinities: the mirror of the floor's law.
#[kani::proof]
fn a_right_or_bottom_edge_is_the_ceiling_unless_within_a_billionth_over_a_whole_pixel() {
    let v: f64 = kani::any();
    kani::assume(!v.is_infinite());
    let r = pixel_edge(v, f64::ceil);
    let x = f64::from(r);
    if v.is_nan() {
        assert!(r == 0);
    } else if v > MOST {
        assert!(r == i32::MAX);
    } else if v <= LEAST {
        assert!(r == i32::MIN);
    } else {
        assert!((x - v).abs() < 1.0);
        if x < v {
            assert!(v - x <= 1.0e-9);
        }
        if x > v {
            assert!(v - (x - 1.0) > 1.0e-9);
        }
        kani::cover!(x < v, "a value just over a whole pixel taken to it");
        kani::cover!((x > v) & (x - v < 1.0e-6), "a value just under a whole pixel taken to it");
        kani::cover!((x > v) & (v - (x - 1.0) < 1.0e-6), "a value further over a whole pixel kept above it");
    }
    kani::cover!(v > MOST, "a value past the largest i32");
}
