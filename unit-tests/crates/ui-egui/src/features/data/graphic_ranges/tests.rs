use super::*;

const NONE: [&str; 4] = ["75 to 100", "50 to 75", "25 to 50", "0 to 25"];

/// The four ranges of `values`, each as "bottom to top".
fn rows(values: &[&str]) -> Vec<String> {
    let values: Vec<String> = values.iter().map(|v| (*v).to_owned()).collect();
    offered(&values).into_iter().map(|(from, to)| format!("{from} to {to}")).collect()
}

#[test]
fn the_four_ranges_of_the_readings_split_the_span_in_decimal_digits() {
    assert_eq!(rows(&["5", "12", "250"]), ["225 to 300", "150 to 225", "75 to 150", "0 to 75"]);
    assert_eq!(rows(&["0.2", "0.5", "0.9"]), ["0.675 to 0.9", "0.45 to 0.675", "0.225 to 0.45", "0 to 0.225"]);
    assert_eq!(rows(&["-30", "10", "40"]), ["22.5 to 40", "5 to 22.5", "-12.5 to 5", "-30 to -12.5"]);
    assert_eq!(rows(&["21", "42", "63"]), ["52.5 to 70", "35 to 52.5", "17.5 to 35", "0 to 17.5"]);
}

#[test]
fn the_four_sets_of_the_second_reading_a_negative_bottom_all_below_zero_four_digits_and_one_value() {
    assert_eq!(rows(&["-33", "10", "47"]), ["27.5 to 50", "5 to 27.5", "-17.5 to 5", "-40 to -17.5"]);
    assert_eq!(rows(&["-40", "-12", "-5"]), ["-10 to 0", "-20 to -10", "-30 to -20", "-40 to -30"]);
    assert_eq!(rows(&["5", "7", "1234"]), ["1500 to 2000", "1000 to 1500", "500 to 1000", "0 to 500"]);
    assert_eq!(rows(&["7", "7", "7"]), ["5.25 to 7", "3.5 to 5.25", "1.75 to 3.5", "0 to 1.75"]);
}

#[test]
fn no_number_but_0_has_the_span_0_to_100_and_a_value_that_is_no_finite_number_is_passed_over() {
    assert_eq!(rows(&["0", "0"]), NONE);
    assert_eq!(rows(&[]), NONE);
    assert_eq!(rows(&["x", "", "inf", "NaN", "1e999", "0x10"]), NONE, "a value that is no finite number is passed over");
}

#[test]
fn a_value_at_one_significant_digit_stays_and_binary_floating_point_has_no_say() {
    assert_eq!(rows(&["0.1", "0.2", "0.3"]), ["0.225 to 0.3", "0.15 to 0.225", "0.075 to 0.15", "0 to 0.075"]);
    assert_eq!(rows(&["0.01", "0.07"]), ["0.0525 to 0.07", "0.035 to 0.0525", "0.0175 to 0.035", "0 to 0.0175"]);
    assert_eq!(rows(&["0.7"])[0], "0.525 to 0.7");
    // A digit past the first goes up by one at the first, and 9 goes up to the next place.
    assert_eq!(rows(&["0.071"])[0], "0.06 to 0.08");
    assert_eq!(rows(&["91"])[0], "75 to 100");
    assert_eq!(rows(&["-91"]), ["-25 to 0", "-50 to -25", "-75 to -50", "-100 to -75"]);
    assert_eq!(rows(&["1234.5", "-0.0345"]), ["1499.99 to 2000", "999.98 to 1499.99", "499.97 to 999.98", "-0.04 to 499.97"]);
}

#[test]
fn exponents_signs_blanks_and_points_are_read_as_a_number_is() {
    assert_eq!(rows(&["1.5e2", " 40 ", "+3"])[0], "150 to 200");
    assert_eq!(rows(&[".5", "5."]), ["3.75 to 5", "2.5 to 3.75", "1.25 to 2.5", "0 to 1.25"]);
    assert_eq!(rows(&["25E-1"])[0], "2.25 to 3");
    assert_eq!(rows(&["0.007"])[0], "0.00525 to 0.007");
    assert_eq!(rows(&["-0"]), NONE);
}

#[test]
fn a_hostile_value_keeps_the_ends_between_ten_to_the_15_and_ten_to_the_minus_15() {
    assert_eq!(rows(&["1e300"])[0], "750000000000000 to 1000000000000000");
    assert_eq!(rows(&["1e-300"])[3], "0 to 0.00000000000000025");
    assert_eq!(rows(&["-1e300", "1e300"])[0], "500000000000000 to 1000000000000000");
    assert_eq!(rows(&["9.5e14"])[0], "750000000000000 to 1000000000000000", "it rounds up to 10^15, the end that is kept");
    assert_eq!(rows(&["9e14"])[0], "675000000000000 to 900000000000000", "a first digit alone stays");
    let long = format!("{}1", "0".repeat(5_000));
    assert_eq!(rows(&[long.as_str()]), NONE, "a text of 5000 characters is passed over");
    assert_eq!(rows(&["1e99999999999999999999"]), NONE, "an exponent past a double is no number");
}
