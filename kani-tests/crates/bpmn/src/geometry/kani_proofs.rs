//! The units of a diagram and its places on the page, for every number a file can hold.

use super::{USUAL_UNITS, strip, units_per_inch};

/// Any number, or none: the units are a number from 1 to 10,000, the file's own where it is one, and else the usual ones.
#[kani::proof]
fn units_are_the_files_in_range_and_else_the_usual_ones() {
    let resolution: Option<f64> = kani::any();
    let units = units_per_inch(resolution);
    assert!((1.0..=10_000.0).contains(&units));
    let is_used = resolution.is_some_and(|said| said >= 1.0 && said <= 10_000.0);
    if is_used {
        assert_eq!(Some(units.to_bits()), resolution.map(f64::to_bits));
    } else {
        assert_eq!(units.to_bits(), USUAL_UNITS.to_bits());
    }
    kani::cover!(is_used, "the file's own");
    kani::cover!(resolution.is_some_and(f64::is_nan), "no number");
    kani::cover!(resolution.is_none(), "none said");
}

/// The strip of a pool's name is what the file gives it, or none at all where that is next to nothing or no number.
#[kani::proof]
fn a_strip_is_as_wide_as_the_file_says_or_none() {
    let before: f64 = kani::any();
    match strip(before) {
        Some(width) => {
            assert!(width.to_bits() == before.to_bits() && width > 0.0);
        }
        None => {
            assert!(before < 1.0 || before.is_nan());
        }
    }
    kani::cover!(strip(before).is_some(), "a strip");
    kani::cover!(before.is_nan(), "no number");
}
