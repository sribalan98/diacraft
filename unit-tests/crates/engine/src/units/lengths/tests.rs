//! The field's lengths and angles: what is typed, what is shown, and back.

use super::*;

pub(super) fn len(text: &str) -> Result<f64, String> {
    parse_length(text, Unit::Inch)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

/// `21 in.` is 21 inches, `1 ft. 5 in.` is 17, and a comma between values is an error.
#[test]
fn the_inventorys_examples_are_what_they_say() {
    assert!(near(len("21 in.").unwrap(), 21.0));
    assert!(near(len("1 ft. 5 in.").unwrap(), 17.0));
    let err = len("1 ft, 5 in").unwrap_err();
    assert!(err.contains("comma"), "{err}");
}

#[test]
fn a_plain_number_is_in_the_unit_the_field_shows() {
    assert!(near(parse_length("3", Unit::Inch).unwrap(), 3.0));
    assert!(near(parse_length("3", Unit::Foot).unwrap(), 36.0));
    assert!(near(parse_length("2", Unit::Millimetre).unwrap(), 2.0 / 25.4));
    assert!(near(parse_length("2 cm", Unit::Inch).unwrap(), 2.0 / 2.54));
    assert!(near(parse_length("1 m", Unit::Inch).unwrap(), 1000.0 / 25.4));
}

#[test]
fn the_marks_for_feet_and_inches_and_the_long_names_are_units() {
    assert!(near(len("3'").unwrap(), 36.0));
    assert!(near(len("4\"").unwrap(), 4.0));
    assert!(near(len("1' 5\"").unwrap(), 17.0));
    assert!(near(len("2 feet 3 inches").unwrap(), 27.0));
    assert!(near(len("1 FT 2 IN").unwrap(), 14.0));
}

#[test]
fn the_four_operations_work_with_units_and_plain_numbers() {
    assert!(near(len("1 ft + 2 in").unwrap(), 14.0));
    assert!(near(len("1 ft - 2").unwrap(), 10.0), "a plain number in a sum is in the field's unit");
    assert!(near(len("10 in / 4").unwrap(), 2.5));
    assert!(near(len("2 * 3 in").unwrap(), 6.0));
    assert!(near(len("(3 + 4) * 2").unwrap(), 14.0));
    assert!(near(len("2 ft / 1 ft * 5").unwrap(), 10.0), "a length over a length is a plain number, which is then in the field's unit");
    assert!(near(len("-3 in + 5").unwrap(), 2.0));
    assert!(near(parse_length("1 + 2", Unit::Foot).unwrap(), 36.0));
}

#[test]
fn an_angle_takes_degrees_radians_and_arithmetic() {
    assert!(near(parse_angle("90").unwrap(), 90.0));
    assert!(near(parse_angle("90 deg").unwrap(), 90.0));
    assert!(near(parse_angle("45\u{b0} * 2").unwrap(), 90.0));
    assert!(near(parse_angle("180 + 45").unwrap(), 225.0));
    assert!(near(parse_angle("1 rad").unwrap(), 180.0 / std::f64::consts::PI));
    assert!(parse_angle("3 in").is_err(), "a length is not an angle");
    assert!(parse_angle("1, 2").unwrap_err().contains("comma"));
}

#[test]
fn a_hostile_coordinate_is_shown_rounded_and_not_as_a_hundred_digits() {
    assert_eq!(number_text(1.0e119), "1e119");
    assert_eq!(number_text(-1.5e30), "-1.5e30");
    assert_eq!(number_text(123_456_789_012.5), "123456789012.5");
    assert!(number_text(f64::MAX).len() < 16, "{}", number_text(f64::MAX));
    assert!(length_text(1.0e200, Unit::Inch).len() < 16);
}

#[test]
fn a_field_shows_numbers_with_no_noise() {
    assert_eq!(number_text(2.5), "2.5");
    assert_eq!(number_text(3.0), "3");
    assert_eq!(number_text(1.0 / 3.0), "0.3333");
    assert_eq!(number_text(-0.00001), "0");
    assert_eq!(number_text(f64::NAN), "0");
    assert_eq!(length_text(17.0, Unit::Inch), "17 in");
    assert_eq!(length_text(17.0, Unit::Foot), "1.4167 ft");
    assert_eq!(length_text(25.4 / 25.4 * 10.0, Unit::Millimetre), "254 mm");
    assert_eq!(angle_text(90.0), "90 deg");
    assert_eq!(angle_text(-90.0), "270 deg");
    assert_eq!(angle_text(359.9999999999), "0 deg");
    assert_eq!(angle_text(f64::INFINITY), "0 deg");
}

#[test]
fn what_is_shown_is_read_back_as_it_was() {
    for inches in [0.0, 1.5, 17.0, 0.3333, 120.0] {
        for unit in [Unit::Inch, Unit::Foot, Unit::Millimetre, Unit::Centimetre] {
            let shown = length_text(inches, unit);
            let read = parse_length(&shown, unit).unwrap();
            // Four places of the field's unit.
            let tolerance = 0.5e-4 * unit.to_internal(1.0);
            assert!((read - inches).abs() <= tolerance + 1.0e-12, "{shown} read as {read}, not {inches}");
        }
    }
}

// ---- measurement units ----------------------------------------------------------------------------------------------------------------

/// The list's twenty, in order, and the `U` each gives the page.
#[test]
fn the_measurement_units_list_holds_the_twenty_in_order() {
    let listed: Vec<(&str, &str)> = MEASURE_UNITS.iter().map(|m| (m.name, m.unit.code())).collect();
    assert_eq!(
        listed,
        [
            ("Inches", "IN_F"),
            ("Feet and Inches", "F_I"),
            ("Yards", "YD"),
            ("Miles", "MI_F"),
            ("Inches (decimal)", "IN"),
            ("Feet (decimal)", "FT"),
            ("Miles (decimal)", "MI"),
            ("Millimeters", "MM"),
            ("Centimeters", "CM"),
            ("Meters", "M"),
            ("Kilometers", "KM"),
            ("Picas", "P"),
            ("Points", "PT"),
            ("Ciceros", "C"),
            ("Didots", "D"),
            ("Weeks", "EW"),
            ("Days", "ED"),
            ("Hours", "EH"),
            ("Minutes", "EM"),
            ("Seconds", "ES"),
        ]
    );
    for m in &MEASURE_UNITS {
        assert_eq!(measure_unit(m.unit), Some(m), "{}", m.name);
        assert_eq!(measure_unit_named(m.name), Some(m), "by its words");
        assert_eq!(measure_unit_named(&m.unit.code().to_lowercase()), Some(m), "by its code, in any case");
        assert!(shows_measurements(m.unit), "{}", m.name);
    }
    assert_eq!(measure_unit_named("  feet and inches ").map(|m| m.unit), Some(Unit::FeetInches));
    for not in ["", "furlongs", "DEG", "NM", "P_PT", "DL", "Inches and Feet"] {
        assert_eq!(measure_unit_named(not), None, "{not:?}");
    }
    assert_eq!(measure_unit(Unit::NauticalMile), None);
}

/// The page's units are its `DrawingScale`'s `U` when that is a length or a unit of time; anything else holds inches.
#[test]
fn a_pages_units_are_its_drawing_scales_or_the_inch() {
    assert_eq!(page_unit("MM"), Unit::Millimetre);
    assert_eq!(page_unit("in_f"), Unit::InchFine);
    assert_eq!(page_unit("F_I"), Unit::FeetInches);
    assert_eq!(page_unit("EW"), Unit::ElapsedWeek, "A unit of time");
    for other in ["", "DEG", "PER", "DATE", "nonsense"] {
        assert_eq!(page_unit(other), Unit::Inch, "{other:?}");
    }
    assert_eq!(inches_per_unit(Unit::FeetInches), 12.0, "the rulers count feet and inches in feet");
    assert_eq!(inches_per_unit(Unit::ElapsedWeek), 7.0, "A week is seven drawing inches");
    assert_eq!(inches_per_unit(Unit::ElapsedHour), 1.0 / 24.0);
    assert_eq!(inches_per_unit(Unit::Millimetre), 1.0 / 25.4);
    // The rulers of a page in feet and inches write inches, as they did; the others write the page's unit.
    assert_eq!(ruler_unit(Unit::FeetInches), Unit::Inch);
    assert_eq!(ruler_unit(Unit::PicaPoints), Unit::Point);
    for m in &MEASURE_UNITS {
        if m.unit != Unit::FeetInches {
            assert_eq!(ruler_unit(m.unit), m.unit, "{}", m.name);
        }
    }
}

/// Each of the twenty shows a length as say, and reads what it shows back as the same length.
#[test]
fn each_unit_shows_a_length_and_reads_it_back() {
    let cases: [(Unit, f64, &str); 20] = [
        (Unit::InchFine, 2.5, "2.5 in"),
        (Unit::FeetInches, 42.0, "3 ft. 6 in."),
        (Unit::Yard, 18.0, "0.5 yd"),
        (Unit::MileFine, 63_360.0, "1 mi"),
        (Unit::Inch, 2.5, "2.5 in"),
        (Unit::Foot, 18.0, "1.5 ft"),
        (Unit::Mile, 31_680.0, "0.5 mi"),
        (Unit::Millimetre, 1.0, "25.4 mm"),
        (Unit::Centimetre, 1.0, "2.54 cm"),
        (Unit::Metre, 1000.0 / 25.4, "1 m"),
        (Unit::Kilometre, 1_000_000.0 / 25.4, "1 km"),
        (Unit::Pica, 1.0, "6 p"),
        (Unit::Point, 1.0, "72 pt"),
        (Unit::Cicero, Unit::Cicero.to_internal(2.0), "2 c"),
        (Unit::Didot, Unit::Didot.to_internal(10.0), "10 d"),
        (Unit::ElapsedWeek, 14.0, "2 ew."),
        (Unit::ElapsedDay, 1.5, "1.5 ed."),
        (Unit::ElapsedHour, 1.0, "24 eh."),
        (Unit::ElapsedMinute, 0.5, "720 em."),
        (Unit::ElapsedSecond, 0.25, "21600 es."),
    ];
    for (unit, inches, text) in cases {
        assert_eq!(length_text(inches, unit), text, "{unit:?}");
        let back = parse_length(text, unit).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert!((back - inches).abs() <= 1.0e-9 * inches.abs().max(1.0), "{text} read as {back}, not {inches}");
    }
    // Every list unit, at lengths that do not come out round: what is shown reads back to four places of the unit.
    for m in &MEASURE_UNITS {
        for inches in [0.0, 0.3333, 1.5, 17.0, 120.0, -7.25] {
            let shown = length_text(inches, m.unit);
            let read = parse_length(&shown, m.unit).unwrap_or_else(|e| panic!("{shown}: {e}"));
            let tolerance = 0.5e-4 * inches_per_unit(m.unit) + 1.0e-9;
            assert!((read - inches).abs() <= tolerance, "{}: {shown} read as {read}, not {inches}", m.name);
        }
    }
}

/// Whole feet and the inches left, the sign once, a carry where the inches round to a foot.
#[test]
fn feet_and_inches_show_whole_feet_and_the_inches_left() {
    let fi = |inches: f64| length_text(inches, Unit::FeetInches);
    assert_eq!(fi(0.0), "0 ft. 0 in.");
    assert_eq!(fi(6.5), "0 ft. 6.5 in.");
    assert_eq!(fi(12.0), "1 ft. 0 in.");
    assert_eq!(fi(-12.5), "-1 ft. 0.5 in.");
    assert_eq!(fi(143.999_99), "12 ft. 0 in.", "inches that round to a foot carry");
    assert_eq!(fi(-0.000_01), "0 ft. 0 in.", "no minus on a length that rounds to nothing");
    assert_eq!(fi(f64::NAN), "0 ft. 0 in.");
    assert!(fi(1.0e200).len() < 20, "a hostile length is shown short: {}", fi(1.0e200));
}

/// A plain number is in the field's unit: feet on a page in feet and inches, the unit of time on a page in one (a day being a drawing inch); a unit of time is taken on such a
/// page and refused on a page in a length; a length is taken on any page.
#[test]
fn plain_numbers_and_units_of_time_follow_the_fields_unit() {
    let near = |a: f64, b: f64| (a - b).abs() < 1.0e-9;
    assert!(near(parse_length("3", Unit::FeetInches).unwrap(), 36.0), "feet");
    assert!(near(parse_length("3 ft. 6 in.", Unit::FeetInches).unwrap(), 42.0));
    assert!(near(parse_length("2", Unit::ElapsedWeek).unwrap(), 14.0));
    assert!(near(parse_length("12", Unit::ElapsedHour).unwrap(), 0.5));
    assert!(near(parse_length("1 day + 12 hours", Unit::ElapsedHour).unwrap(), 1.5));
    assert!(near(parse_length("1 ed. + 6 eh.", Unit::ElapsedDay).unwrap(), 1.25));
    assert!(near(parse_length("2 in", Unit::ElapsedDay).unwrap(), 2.0), "a length on a page in days");
    assert!(parse_length("1 day", Unit::Inch).is_err(), "a unit of time on a page in inches is no length");
    assert!(near(parse_length("6 p", Unit::Inch).unwrap(), 1.0));
    assert!(near(parse_length("2 picas", Unit::Point).unwrap(), 1.0 / 3.0));
    assert!(near(parse_length("1 cicero", Unit::Inch).unwrap(), Unit::Cicero.to_internal(1.0)));
    assert!(near(parse_length("12", Unit::Didot).unwrap(), Unit::Cicero.to_internal(1.0)), "twelve didots are a cicero");
    assert!(parse_length("2 ed", Unit::Degree).is_err());
}
