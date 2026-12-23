use std::sync::Arc;

use diacraft_doc::{Cell, FormulaSlot, Value};

use super::{
    BAND_SUFFIX, DIAMOND, MARKER_PREFIX, OwnMarker, Reader, SIZE_BASES, cells, diamond_width, own_marker, parse_marker, same_cell, size_class, spread,
};
use crate::limits::Limits;

/// A cell holding `text` as a value of its own allocation (not shared with any other cell's).
fn valued(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A cell with the local formula `source` (its own parse).
fn formula(source: &str) -> Cell {
    Cell { formula: FormulaSlot::Local(Arc::new(diacraft_formula::parse(source))), ..Cell::default() }
}

#[test]
fn short_texts_are_compared_as_they_are_and_the_bytes_read_are_counted() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    assert!(same_cell(&mut r, &valued("0.25"), &valued("0.25")));
    assert_eq!(r.report.work.compared_bytes, 4, "equal texts of two places are read");
    assert!(!same_cell(&mut r, &valued("0.25"), &valued("0.26")));
    assert_eq!(r.report.work.compared_bytes, 8);
    // Different lengths are different without a byte read, and so is a missing value.
    assert!(!same_cell(&mut r, &valued("0.25"), &valued("0.2")));
    assert!(!same_cell(&mut r, &valued("0.25"), &Cell::default()));
    assert!(!same_cell(&mut r, &Cell::default(), &valued("0.25")));
    assert_eq!(r.report.work.compared_bytes, 8);
    // Two cells with no value and no formula are the same.
    assert!(same_cell(&mut r, &Cell::default(), &Cell::default()));
    assert_eq!(r.report.work.compared_bytes, 8);
    // One value in two cells is one text at one address: the same, and nothing is read.
    let shared = valued("0.25");
    assert!(same_cell(&mut r, &shared, &shared.clone()));
    assert_eq!(r.report.work.compared_bytes, 8);
}

#[test]
fn a_text_of_the_short_limit_is_read_and_a_longer_one_is_told_by_its_address() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let of = |len: usize, last: char| format!("{}{last}", "a".repeat(len - 1));
    let short = cells::SHORT_TEXT;
    // At the limit, equal texts of two places are the same and different ones are not; both are read.
    assert!(same_cell(&mut r, &valued(&of(short, 'a')), &valued(&of(short, 'a'))));
    assert!(!same_cell(&mut r, &valued(&of(short, 'a')), &valued(&of(short, 'b'))));
    assert_eq!(r.report.work.compared_bytes, 2 * short as u64);
    // One byte past it, a text is the same as the text it is (one shared value, one address) and as no other: no byte is read, and a
    // copy of the same bytes that is not the shared value is not the same (a cell written that need not be, never one dropped).
    let long = valued(&of(short + 1, 'a'));
    assert!(same_cell(&mut r, &long, &long.clone()));
    assert!(!same_cell(&mut r, &long, &valued(&of(short + 1, 'a'))), "a copy is another value");
    assert!(!same_cell(&mut r, &long, &valued(&of(short + 1, 'b'))));
    assert!(!same_cell(&mut r, &long, &valued(&of(short + 2, 'a'))));
    assert_eq!(r.report.work.compared_bytes, 2 * short as u64);
}

#[test]
fn a_formula_text_is_told_the_same_way_as_a_value() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let long = "Width*0.5+".repeat(cells::SHORT_TEXT) + "Height";
    let (a, b, c) = (formula(&long), formula(&long), formula(&long.replace("Height", "Heighu")));
    assert_eq!(long.len(), c.formula.text().map_or(0, str::len), "equal lengths");
    assert_ne!(Some(long.as_str()), c.formula.text());
    // One parse in two cells is one text: the same. Two parses of a long text, equal or not, are told by their address, and read nowhere.
    assert!(same_cell(&mut r, &a, &a.clone()));
    assert!(!same_cell(&mut r, &a, &b));
    assert!(!same_cell(&mut r, &a, &c));
    assert_eq!(r.report.work.compared_bytes, 0);
    // A short formula is read, and the markers are words.
    assert!(same_cell(&mut r, &formula("Width*0.5"), &formula("Width*0.5")));
    assert!(!same_cell(&mut r, &formula("Width*0.5"), &formula("Width*0.6")));
    assert_eq!(r.report.work.compared_bytes, 18);
    let marker = |slot: FormulaSlot| Cell { formula: slot, ..Cell::default() };
    assert!(same_cell(&mut r, &marker(FormulaSlot::Inherit), &marker(FormulaSlot::Inherit)));
    assert!(same_cell(&mut r, &marker(FormulaSlot::NoFormula), &marker(FormulaSlot::NoFormula)));
    assert!(!same_cell(&mut r, &marker(FormulaSlot::Inherit), &marker(FormulaSlot::NoFormula)));
    assert!(!same_cell(&mut r, &marker(FormulaSlot::Absent), &marker(FormulaSlot::Inherit)));
    assert!(!same_cell(&mut r, &marker(FormulaSlot::Absent), &formula("Width")));
    // A cell is the same only when its value and its formula both are.
    let both = |f: &str, v: &str| Cell { formula: formula(f).formula, value: Some(Value::from_text(v)), ..Cell::default() };
    assert!(same_cell(&mut r, &both("Width", "1"), &both("Width", "1")));
    assert!(!same_cell(&mut r, &both("Width", "1"), &both("Width", "2")));
    assert!(!same_cell(&mut r, &both("Width", "1"), &both("Height", "1")));
}

#[test]
fn diacraft_s_markers_by_their_exact_names() {
    assert_eq!(own_marker("DiaCraft_20_end_20_13"), Some(13));
    assert_eq!(own_marker("DiaCraft_20_end_20_1"), Some(1));
    assert_eq!(own_marker("DiaCraft_20_end_20_45"), Some(45));
    for other in ["DiaCraft_20_end_20_013", "DiaCraft_20_end_20_+5", "DiaCraft_20_end_20_0", "DiaCraft_20_end_20_46", "DiaCraft_end_13", "Arrow"] {
        assert_eq!(own_marker(other), None, "{other}");
    }
}

#[test]
fn a_band_suffix_is_read_as_the_class_and_any_other_spelling_is_no_marker_of_diacraft_s() {
    let own = |n: u32, band: Option<u32>| Some(OwnMarker { number: n, band });
    assert_eq!(parse_marker("DiaCraft_20_end_20_16_20_t23"), own(16, Some(23)));
    assert_eq!(parse_marker("DiaCraft_20_end_20_4_20_t1"), own(4, Some(1)));
    assert_eq!(parse_marker("DiaCraft_20_end_20_45_20_t99"), own(45, Some(99)));
    assert_eq!(parse_marker("DiaCraft_20_end_20_16"), own(16, None));
    assert_eq!(own_marker("DiaCraft_20_end_20_16_20_t23"), Some(16));
    for bad in [
        "DiaCraft_20_end_20_16_20_t0",
        "DiaCraft_20_end_20_16_20_t023",
        "DiaCraft_20_end_20_16_20_t100",
        "DiaCraft_20_end_20_16_20_T23",
        "DiaCraft_20_end_20_16_20_t",
        "DiaCraft_20_end_20_16_20_t+23",
        "DiaCraft_20_end_20_16_20_t-23",
        "DiaCraft_20_end_20_16_20_t2 3",
        "DiaCraft_20_end_20_16_20_t23_",
        "DiaCraft_20_end_20_16_t23",
        "DiaCraft_20_end_20_16 _20_t23",
        "DiaCraft_20_end_20__20_t23",
        "DiaCraft_20_end_20_0_20_t23",
        "DiaCraft_20_end_20_46_20_t23",
        "DiaCraft_20_end_20_1234_20_t23",
        "diacraft_20_end_20_16",
        "DiaCraft_20_end_20_100",
        "DiaCraft_20_end_20_999",
        "DiaCraft_20_end_20_16_20_t100",
        "DiaCraft_20_end_20_16_20_t999",
        "DiaCraft_20_end_20_4294967296",
    ] {
        assert_eq!(parse_marker(bad), None, "{bad}");
    }
    // A long run of digits is no number of ours, however many there are.
    let long = "9".repeat(1_000_000);
    assert_eq!(parse_marker(&format!("{MARKER_PREFIX}{long}")), None);
    assert_eq!(parse_marker(&format!("{MARKER_PREFIX}16{BAND_SUFFIX}{long}")), None);
    assert_eq!(parse_marker(&format!("{MARKER_PREFIX}{}", "1".repeat(1_000))), None);
}

#[test]
fn every_number_has_a_spread_and_the_size_class_is_the_nearest_within_a_tenth_of_a_point() {
    for n in 1..=45 {
        assert!(spread(n).is_some(), "{n}");
    }
    assert_eq!((spread(0), spread(46), spread(254)), (None, None, None));
    // Number 13 (spread 2) at 0.75 pt: the classes are 2 x (base + 0.75).
    for (class, base) in SIZE_BASES.iter().enumerate() {
        let width = 2.0 * (base + 0.75);
        assert_eq!(size_class(13, 0.75, width), Some(class));
        assert_eq!(size_class(13, 0.75, width + 0.099), Some(class));
        assert_eq!(size_class(13, 0.75, width - 0.099), Some(class));
        assert_eq!(size_class(13, 0.75, width + 0.101), None);
        assert_eq!(size_class(13, 0.75, width - 0.101), None);
    }
    // No width matches two classes: the nearest is the one, and a width between two that is far from both is none.
    assert_eq!(size_class(13, 0.75, 2.0 * (2.52 + 0.75) + 0.54 / 2.0), None);
    assert_eq!(size_class(99, 0.75, 6.54), None, "a number with no spread has no class");
    assert_eq!(size_class(13, 0.75, f64::NAN), None);
}

/// The filled diamond is the marker `DiaCraft_20_end_20_254` with no band, wide as ten boxes are tall, and its class is read back from that width at the line's weight.
#[test]
fn the_filled_diamond_is_marker_254_with_no_band_and_its_class_is_read_from_a_width_that_follows_the_weight() {
    let own = |band: Option<u32>| Some(OwnMarker { number: DIAMOND, band });
    assert_eq!(parse_marker("DiaCraft_20_end_20_254"), own(None));
    assert_eq!(own_marker("DiaCraft_20_end_20_254"), Some(DIAMOND));
    for bad in [
        "DiaCraft_20_end_20_254_20_t23",
        "DiaCraft_20_end_20_0254",
        "DiaCraft_20_end_20_+254",
        "DiaCraft_20_end_20_2540",
        "DiaCraft_20_end_20_253",
        "DiaCraft_20_end_20_255",
        "DiaCraft_20_end_20_254_20_",
    ] {
        assert_eq!(parse_marker(bad), None, "{bad}");
    }
    // The width at Medium is ten weights (the box is as tall as the line is heavy), and at another class the weight times that class's unit over the Medium unit.
    assert!((diamond_width(2.52, 0.75) - 7.5).abs() < 1e-12 && (diamond_width(2.52, 3.0) - 30.0).abs() < 1e-12);
    assert!((diamond_width(3.96, 0.75) - 7.5 * (3.96 + 0.75) / (2.52 + 0.75)).abs() < 1e-12);
    assert_eq!(diamond_width(18.0, 0.0), 0.0, "a box with no height has no width");
    for weight in [0.25, 0.75, 1.5, 6.0, 40.0] {
        for (class, base) in SIZE_BASES.iter().enumerate() {
            let width = diamond_width(*base, weight);
            assert_eq!(size_class(DIAMOND, weight, width), Some(class), "class {class} at {weight} pt");
            assert_eq!(size_class(DIAMOND, weight, width + 0.05), Some(class));
        }
    }
    // A weight of 0 has no width to tell a class by, and a width far from every class is none.
    assert_eq!(size_class(DIAMOND, 0.0, 0.0), None);
    assert_eq!(size_class(DIAMOND, f64::NAN, 7.5), None);
    assert_eq!(size_class(DIAMOND, 0.75, 7.5 + 100.0), None);
    assert_eq!(size_class(DIAMOND, 0.75, f64::NAN), None);
}
