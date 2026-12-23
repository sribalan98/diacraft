use super::*;

fn page(unit: Unit, drawing_scale: f64) -> PageSettings {
    PageSettings { ruler_unit: unit, drawing_scale, ..PageSettings::default() }
}

#[test]
fn a_typed_length_is_read_in_the_pages_unit_and_carried_through_the_drawing_scale() {
    // Inches, scale 1: the number as it is; a unit typed is honoured.
    assert_eq!(cells_of("0.25", &page(Unit::Inch, 1.0)), Ok(0.25));
    assert_eq!(cells_of("0.25 in", &page(Unit::Inch, 1.0)), Ok(0.25));
    assert!((cells_of("1 ft", &page(Unit::Inch, 1.0)).unwrap() - 12.0).abs() < 1e-12);
    // A metric page: a number with no unit is in millimetres, and 25.4 of them are an inch.
    assert!((cells_of("25.4", &page(Unit::Millimetre, 1.0)).unwrap() - 1.0).abs() < 1e-12);
    assert!((cells_of("2.54 cm", &page(Unit::Millimetre, 1.0)).unwrap() - 1.0).abs() < 1e-12);
    // At a scale of 1 paper inch to 48 drawing inches the drawing scale is 1/48: 12 drawing inches are a quarter of a paper inch, the cells' own units.
    assert!((cells_of("12", &page(Unit::Inch, 1.0 / 48.0)).unwrap() - 0.25).abs() < 1e-12);
    // Words for what is not a length.
    for bad in ["", "abc", "1,5", "NaN", "inf", "1 ft, 5 in"] {
        assert!(cells_of(bad, &page(Unit::Inch, 1.0)).is_err(), "{bad:?}");
    }
    assert!(cells_of("1e308 ft", &page(Unit::Inch, 1.0e10)).is_err(), "an overflow is refused in words");
}

#[test]
fn the_flags_the_boxes_say_are_the_sum_of_one_two_and_four() {
    let dialog =
        |periodic, circles, abrupt| FitCurveDialog { text: String::new(), settings: PageSettings::default(), periodic, circles, abrupt, error: None };
    assert_eq!(dialog(false, false, false).flags(), 0);
    assert_eq!(dialog(true, false, false).flags(), 1);
    assert_eq!(dialog(false, true, false).flags(), 2);
    assert_eq!(dialog(false, false, true).flags(), 4);
    assert_eq!(dialog(true, true, true).flags(), 7);
}

#[test]
fn only_the_four_metric_lengths_make_a_page_metric() {
    for unit in [Unit::Millimetre, Unit::Centimetre, Unit::Metre, Unit::Kilometre] {
        assert!(is_metric(unit));
    }
    for unit in [Unit::Inch, Unit::Foot, Unit::Point, Unit::Yard] {
        assert!(!is_metric(unit));
    }
}
