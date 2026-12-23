use super::*;

/// The edge: 8 is within and a hair above it is, but the tolerance ends there.
#[test]
fn the_range_is_eight_either_way_with_a_hair_of_tolerance_at_the_edge() {
    for within in [1.0, 2.0, 5.0, 8.0, 8.0 * (1.0 + 1.0e-12), 1.0 / 8.0, 0.5, 0.125 * (1.0 - 1.0e-12), 8.000_000_000_000_002] {
        assert_eq!(class_of(within), Class::Within, "{within}");
    }
    for beyond in [8.34, 8.333_333, 9.0, 10.0, 100.0, 1.0e300, 1.0 / 8.34, 0.1, 0.02, 1.0e-300, f64::MIN_POSITIVE, 5.0e-324] {
        assert_eq!(class_of(beyond), Class::Beyond, "{beyond}");
    }
    // The tolerance is a relative 1E-9 and no more.
    assert_eq!(class_of(8.0 * (1.0 + 1.0e-8)), Class::Beyond);
    assert_eq!(class_of(1.0 / (8.0 * (1.0 + 1.0e-8))), Class::Beyond);
}

/// A ratio that is not a finite number above 0 is within, for the planner to say so in words; nothing divides by it.
#[test]
fn a_ratio_that_is_not_a_usable_number_is_within() {
    for ratio in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, -1.0, -100.0, f64::MIN] {
        assert_eq!(class_of(ratio), Class::Within, "{ratio}");
    }
}

/// A scale cell that is absent, 0, negative or not a number reads as one inch, each by itself.
#[test]
fn a_scale_cell_that_cannot_be_used_reads_as_one_inch_each_by_itself() {
    for bad in [None, Some(0.0), Some(-3.0), Some(f64::NAN), Some(f64::INFINITY), Some(f64::NEG_INFINITY), Some(-0.0)] {
        assert_eq!(usable_length(bad), 1.0, "{bad:?}");
    }
    assert_eq!(usable_length(Some(0.5)), 0.5);
    assert_eq!(scale_of(Some(0.0), Some(1.0)), 1.0, "a master page of PageScale 0 and DrawingScale 1 is at 1:1");
    assert_eq!(scale_of(None, None), 1.0);
    assert_eq!(scale_of(Some(2.0), Some(f64::NAN)), 2.0, "the cell that is usable counts");
    assert_eq!(scale_of(Some(1.0), Some(100.0)), 0.01);
}

/// The ratios of the vectors: V1 (5), V2 (10), V5 (8), V6 (8.33), V7 (1/9 and 1/8) and the unusable ones.
#[test]
fn the_ratios_of_the_vectors_are_worked_out_as_they_say() {
    let at = |paper: f64, drawing: f64| paper / drawing;
    let beyond = |master: f64, page: f64| Scaling::of(master, page).beyond();
    assert!(!beyond(at(0.5, 12.0), at(1.0, 120.0)), "r = 5");
    assert!(beyond(at(0.5, 12.0), at(1.0, 240.0)), "r = 10");
    assert!(!beyond(at(1.0, 12.0), at(0.125, 12.0)), "r = 8");
    assert!(beyond(at(1.0, 12.0), at(0.393_701, 39.3701)), "r = 8.33");
    assert!(beyond(1.0, 9.0), "a page at 9:1");
    assert!(!beyond(1.0, 8.0), "a page at 8:1");
    assert_eq!(Scaling::of(at(0.5, 12.0), at(1.0, 240.0)).factor().map(|r| (r * 1.0e9).round() / 1.0e9), Some(10.0));
}

/// A ratio that overflows, underflows or is not a number makes no scaling and says why; a size past the cap does too.
#[test]
fn a_ratio_or_a_size_that_is_not_usable_is_said_in_words() {
    for (master, page) in [(1.0e300, 1.0e-300), (1.0e-300, 1.0e300), (f64::NAN, 1.0), (1.0, f64::NAN), (f64::INFINITY, 1.0), (1.0, 0.0), (0.0, 1.0)] {
        let s = Scaling::of(master, page);
        assert!(!s.beyond() && s.factor().is_none(), "{master}/{page}");
        assert!(s.note().is_some_and(|n| n.contains("not scaled") && n.contains("not a number")), "{master}/{page}: {:?}", s.note());
    }
    let big = Scaling::of(1.0e300, 1.0);
    assert!(big.beyond() && big.note().is_none());
    assert_eq!(big.scale(1.0e10), None, "an infinite width is not written");
    assert_eq!(big.scale(1.0e-300).map(|n| (n - 1.0).abs() < 1.0e-12), Some(true), "a width that fits is");
    let down = big.too_big();
    assert!(!down.beyond() && down.note().is_some_and(|n| n.contains("1e300")), "{:?}", down.note());
    assert_eq!(down.scale(7.0), Some(7.0), "dropped as within: nothing is scaled");
    assert_eq!(Scaling::of(100.0, 1.0).scale(2.0e5), None, "past the cap for a length");
}

/// No drop follows the page when asked not to (Change Shape's trial instance), and an unscaled scaling changes no value.
#[test]
fn no_scale_is_followed_when_none_is_asked() {
    let none = Scaling::none();
    assert!(!none.beyond() && none.factor().is_none() && none.note().is_none());
    assert_eq!(none.scale(123.456), Some(123.456));
    assert_eq!(none.scale(f64::INFINITY), Some(f64::INFINITY), "a value that is not scaled is passed on as it is: the caller's own checks refuse it");
}
