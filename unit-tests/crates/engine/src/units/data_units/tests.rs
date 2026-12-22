use super::*;
use crate::lengths::MEASURE_UNITS;
use diacraft_units::{Measure, parse_unit};

#[test]
fn the_lists_hold_what_the_dialog_shows() {
    assert_eq!(NUMBER_UNITS.len(), 21);
    let greyed: Vec<&str> = NUMBER_UNITS.iter().filter(|u| u.code == UnitCode::Unknown).map(|u| u.name).collect();
    assert_eq!(greyed, ["Deg-Min-Sec", "Min-Sec", "Seconds"]);
    // The duration order is the one read on 2026-12-13.
    assert_eq!(DURATION_UNITS.map(|u| u.name), ["Days", "Weeks", "Hours", "Minutes", "Seconds"]);
}

/// The order read on 2026-12-13 in the reference's Measurement units list.
#[test]
fn the_measurement_units_are_in_the_order_census_c_ldb_7_read() {
    assert_eq!(
        NUMBER_UNITS.map(|unit| unit.name),
        [
            "None",
            "Inches",
            "Feet and Inches",
            "Yards",
            "Miles",
            "Inches (decimal)",
            "Feet (decimal)",
            "Miles (decimal)",
            "Millimeters",
            "Centimeters",
            "Meters",
            "Kilometers",
            "Picas",
            "Points",
            "Ciceros",
            "Didots",
            "Degrees",
            "Deg-Min-Sec",
            "Min-Sec",
            "Seconds",
            "Radians",
        ]
    );
}

/// The order read on 2026-12-13 in the reference's Duration units list.
#[test]
fn the_duration_units_are_in_the_order_census_c_ldb_7_read() {
    assert_eq!(DURATION_UNITS.map(|unit| unit.name), ["Days", "Weeks", "Hours", "Minutes", "Seconds"]);
}

#[test]
fn every_code_is_a_unit_of_the_formula_language_of_the_right_kind() {
    for unit in NUMBER_UNITS.iter().filter_map(|u| match u.code {
        UnitCode::Code(code) => Some(code),
        _ => None,
    }) {
        let parsed = parse_unit(unit).unwrap_or_else(|| panic!("{unit} is no unit"));
        assert!(matches!(parsed.measure(), Measure::Length | Measure::Angle), "{unit}");
    }
    for unit in DURATION_UNITS {
        let UnitCode::Code(code) = unit.code else { panic!("a duration unit with no code") };
        assert_eq!(parse_unit(code).map(|u| u.measure()), Some(Measure::Duration), "{code}");
    }
    assert!(unit_code(&DURATION_UNITS, DEFAULT_DURATION_UNIT).is_some());
}

/// The lengths are spelled as Page Properties spells them, so a column's `Feet and Inches` is the page's.
#[test]
fn a_length_has_the_code_page_properties_gives_its_words() {
    for unit in NUMBER_UNITS {
        if let (UnitCode::Code(code), Some(page)) = (unit.code, MEASURE_UNITS.iter().find(|m| m.name == unit.name)) {
            assert_eq!(page.unit.code(), code, "{}", unit.name);
        }
    }
}

#[test]
fn the_window_offers_every_currency_but_the_two_that_name_none() {
    let offered = offered_currency_codes();
    assert_eq!(offered.len(), 190);
    assert!(offered.contains(&"EUR") && !offered.contains(&"SYS") && !offered.contains(&"XXX"));
}

#[test]
fn a_code_is_read_in_any_case_and_no_other_word_is() {
    assert_eq!(unit_code(&NUMBER_UNITS, "cm"), Some("CM"));
    assert_eq!(unit_code(&NUMBER_UNITS, "Centimeters"), None);
    assert_eq!(unit_code(&NUMBER_UNITS, "ED"), None);
    assert_eq!(unit_code(&DURATION_UNITS, "ed"), Some("ED"));
    assert_eq!(unit_code(&NUMBER_UNITS, ""), None);
}
