//! Kani harnesses of the room a field of a legend needs (`natural_of`), at 1, 96 and 25.4 drawing units to the inch. What is out of reach and what
//! holds by reading are the last section of this file.
use super::*;

macro_rules! natural_room {
    ($name:ident, $k:expr, $most:literal) => {
        /// `natural_of` for a field of a picked heading and up to the given number of entries of picked sizes, at the given drawing units to the inch: the room is
        /// finite, at least as wide as the narrowest list and its margins, at least as high as the band and the margins, as wide as each entry and its margins, as
        /// high as each entry with the band and the margins, and for no entry as high as the empty list with the band and the margins.
        #[kani::proof]
        #[kani::unwind(5)]
        fn $name() {
            let k: f64 = $k;
            let need = Need { heading: pick(HEADINGS, k), entries: entries(0, $most, || (pick(WIDTHS, k), pick(HEIGHTS, k))) };
            let (width, height) = natural_of(&need, k);
            let (margin, band) = (MARGIN * k, BAND * k);
            assert!(width.is_finite() & height.is_finite(), "a finite room");
            assert!(width >= MIN_LIST * k + 2.0 * margin, "the narrowest list and its margins");
            assert!(height >= band + 2.0 * margin, "the band and the margins");
            for (wide, high) in &need.entries {
                assert!(width >= wide + 2.0 * margin, "an entry and its margins across");
                assert!(height >= band + 2.0 * margin + high, "an entry, the band and the margins up and down");
            }
            if need.entries.is_empty() {
                assert!(height == band + 2.0 * margin + EMPTY_LIST * k, "the empty list, the band and the margins");
            }
            kani::cover!(need.entries.len() == $most, "the most entries");
            kani::cover!(need.entries.is_empty(), "no entry");
            kani::cover!(need.heading - 2.0 * margin > MIN_LIST * k, "a heading wider than the narrowest list");
            kani::cover!(need.entries.iter().any(|e| e.0 > MIN_LIST * k), "an entry wider than the narrowest list");
        }
    };
}

// `natural_of`: the room of a field's container is finite, holds the narrowest list and its margins, the heading band and the margins, and each entry
// with the margins round it; a field of no entry gets the empty list. The sizes are whole sixty-fourths of an inch picked from short lists by a
// symbolic index, and a field has 0 to 3 entries.
natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_1, 1.0, 3);
natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_96, 96.0, 3);
natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_25_4, 25.4, 3);

/// Widths and heights of an entry and widths of a heading, in inches.
const WIDTHS: [f64; 3] = [0.0, 0.703_125, 3.015_625];
const HEIGHTS: [f64; 3] = [0.0, 0.203_125, 1.015_625];
const HEADINGS: [f64; 2] = [0.0, 2.375];

/// One length of `list`, in inches, made drawing units at `k` to the inch, picked by a symbolic index.
fn pick<const N: usize>(list: [f64; N], k: f64) -> f64 {
    let mut units = list;
    for length in &mut units {
        *length *= k;
    }
    let at: usize = kani::any();
    kani::assume(at < N);
    units[at]
}

/// `least` to `most` (at most 3) entries, each of the size `size` gives.
fn entries(least: u8, most: u8, size: impl Fn() -> (f64, f64)) -> Vec<(f64, f64)> {
    let count: u8 = kani::any();
    kani::assume((least <= count) & (count <= most));
    let (a, b, c) = (size(), size(), size());
    match count {
        0 => Vec::new(),
        1 => vec![a],
        2 => vec![a, b],
        _ => vec![a, b, c],
    }
}

// --- Not proved here ---

// Out of reach: `lay_out`. Its harnesses, one for each direction, each number of drawing units to the inch (1 and 96) and each
// axis, over two fields of 0 to 2 entries of picked sizes, ran CBMC out of memory (20 GB) in its propositional reduction, and so did their one
// smaller retry (1 or 2 entries of two sizes, one place for the corner). An exact model of the sums in binary64 finds that two edges that meet,
// worked out by different sums, can differ by a few units in the last place, as the band (0.295 in) and the spacing (1.5 mm) are not sums of powers
// of two.
//
// By reading: `entry_width` is never below `natural` (`natural.max(whole)`, and `max` gives `natural` when `whole` is NaN); `clean` turns every
// control character into a space and keeps at most [`MAX_LABEL_CHARS`] characters (`take`).
