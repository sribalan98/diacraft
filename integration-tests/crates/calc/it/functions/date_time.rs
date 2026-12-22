//! Every vector of the batch, as data, and the currency and date rows.

use std::sync::Arc;

use diacraft_calc::{EvalCtx, EvalOptions, Evaluator, iso_to_serial};
use diacraft_doc::DocProps;

use crate::{E, check_table, eval, eval_with, fixed_clock, mismatch, probe};

const TABLE: &str = include_str!("date_time.tsv");

/// A date as the spec prints it, by its serial.
fn d(iso: &str) -> E {
    E::Date(iso_to_serial(iso).unwrap())
}

fn clocked(formula: &str, now: &str) -> diacraft_calc::Value {
    eval_with(|s| s, formula, EvalOptions { clock: fixed_clock(now, 0), ..EvalOptions::default() })
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

fn vectors(case: &str) -> Vec<(&'static str, &'static str, E)> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| {
            let formula = leak(r.get("formula"));
            let expected = match r.get("result") {
                "n" => E::N(r.f64("number")),
                "u" => E::U(r.f64("number"), diacraft_units::parse_unit(r.get("unit")).unwrap()),
                "b" => E::B(r.bool("text")),
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                "date" => E::Date(r.f64("number")),
                "iso" => d(r.get("text")),
                "cy" => E::Cy(r.f64("number"), leak(r.get("text"))),
                other => panic!("date_time.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

fn clock_cases(case: &str) -> Vec<(&'static str, i32, &'static str)> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| (leak(r.get("formula")), i32::try_from(r.i64("number")).unwrap(), leak(r.get("text"))))
        .collect()
}

#[test]
fn all_vectors() {
    check_table(&vectors("all_vectors"));
}

#[test]
fn cy() {
    check_table(&vectors("cy"));
    let v = eval("CY(12.5,\"EUR\")");
    let e = diacraft_calc::encode(&v).unwrap();
    assert_eq!((e.v.as_str(), e.u.as_deref()), ("12.5000EUR", Some("CY")), "Four decimals and the code with no space");
    let e = diacraft_calc::encode(&eval("CY(1,126)")).unwrap();
    assert_eq!(e.v, "1.0000ERN", "CY");
    assert_eq!(diacraft_calc::decode("12.5000EUR", Some("CY"), None), eval("CY(12.5,\"EUR\")"));
}

#[test]
fn currency_rows_of_the_operators() {
    check_table(&vectors("currency_rows_of_the_operators"));
}

#[test]
fn date_arithmetic_rows_of_the_operators() {
    check_table(&vectors("date_arithmetic_rows_of_the_operators"));
}

#[test]
fn date() {
    check_table(&vectors("date"));
}

#[test]
fn datetime_and_the_strings_it_reads() {
    check_table(&vectors("datetime_and_the_strings_it_reads"));
    // A string with no year reads the clock.
    let v = clocked("DATETIME(\"1:30 PM July 19\")", "2031-01-01T00:00:00");
    assert_eq!(mismatch(&v, &d("2031-07-19T13:30:00")), None, "{v:?}");
    let v = eval("DATETIME(\"1:30 PM July 19\")");
    assert_eq!(mismatch(&v, &E::Unsupported), None, "with no clock the year is unknown: {v:?}");
}

#[test]
fn the_parts_of_a_date() {
    check_table(&vectors("the_parts_of_a_date"));
}

#[test]
fn time_and_timevalue() {
    check_table(&vectors("time_and_timevalue"));
}

#[test]
fn now_and_the_document_dates_take_the_clock_and_zone_as_inputs() {
    let v = clocked("NOW()", "2031-03-07T16:05:09");
    assert_eq!(mismatch(&v, &d("2031-03-07T16:05:09")), None, "{v:?}");
    let diacraft_calc::Value::Number(q) = v else { panic!() };
    assert!((q.stored - 47914.6702).abs() < 1e-4);
    let v = eval("NOW()");
    assert_eq!(mismatch(&v, &E::Unsupported), None, "with no clock, NOW has no value: {v:?}");
    // The DOC* vectors: `modified` 20:05:09 UTC, and a zone `offset` from UTC.
    let props = |stamp: &str| DocProps {
        created: Some(Arc::from(stamp)),
        modified: Some(Arc::from(stamp)),
        last_printed: Some(Arc::from(stamp)),
        ..DocProps::default()
    };
    let doc_value = |formula: &str, offset_seconds: i32| {
        let (mut doc, at) = probe(|s| s, formula);
        doc.props = Arc::new(props("2031-03-07T20:05:09Z"));
        let options = EvalOptions { clock: fixed_clock("2031-03-07T16:05:09", offset_seconds), ..EvalOptions::default() };
        let mut ctx = EvalCtx::new(options, Default::default());
        Evaluator::new(&doc, &mut ctx).evaluate(&at)
    };
    for (formula, offset, want) in clock_cases("document_dates") {
        let v = doc_value(formula, offset);
        assert_eq!(mismatch(&v, &d(want)), None, "{formula} at {offset}: {v:?}");
    }
    // With no `modified` property there is no date to give.
    let v = eval("DOCLASTSAVE()");
    assert_eq!(mismatch(&v, &E::Unsupported), None, "{v:?}");
}

#[test]
fn a_date_is_written_as_iso_text_with_whole_seconds() {
    let e = diacraft_calc::encode(&eval("DATE(2031,3,7)")).unwrap();
    assert_eq!((e.v.as_str(), e.u.as_deref()), ("2031-03-07T00:00:00", Some("DATE")));
    let e = diacraft_calc::encode(&eval("DATETIME(35580.6337)")).unwrap();
    assert_eq!(e.v, "1997-05-30T15:12:32", "rounded to the nearest second, not cut");
    assert_eq!(diacraft_calc::decode("2031-03-07T16:05:09", Some("DATE"), None), eval("DATETIME(\"2031-03-07T16:05:09\")"));
}

/// (chrono to jiff): the text of a serial at the ends of the calendar, pinned before the change (what chrono wrote) and passing after it. A negative year is a minus
/// sign and four digits, and the last day of 9999 is whole.
#[test]
fn the_text_of_a_serial_at_the_ends_of_the_calendar_is_what_it_was() {
    for (serial, want) in [
        (-1_000_000.0, "-0838-02-02T00:00:00"),
        (-693_959.0, "0000-01-01T00:00:00"),
        (-693_960.0, "-0001-12-31T00:00:00"),
        (-693_961.5, "-0001-12-30T12:00:00"),
        (-2_000_000.0, "-3576-03-07T00:00:00"),
        (-693_594.0, "0000-12-31T00:00:00"),
        (-1_000_000.25, "-0838-02-02T06:00:00"),
        (2_958_465.0, "9999-12-31T00:00:00"),
        (2_958_465.999_99, "9999-12-31T23:59:59"),
    ] {
        assert_eq!(diacraft_calc::serial_to_iso(serial).as_deref(), Some(want), "serial {serial}");
    }
    check_table(&vectors("the_text_of_a_serial_at_the_ends_of_the_calendar_is_what_it_was"));
}

/// The first day past the end of 9999 is no date a part can give (the project rule: `#VALUE!` and no panic at any value). chrono held years to 262,143, and a serial
/// up to 3,000,000 (the year 10113) had a year; jiff holds 9999, and the spec's rule is what is left.
#[test]
fn a_serial_past_the_end_of_9999_gives_no_part_and_no_text() {
    check_table(&vectors("a_serial_past_the_end_of_9999_gives_no_part_and_no_text"));
    assert_eq!(diacraft_calc::serial_to_iso(2_958_466.0), None);
    assert_eq!(diacraft_calc::serial_to_iso(3_000_000.0), None);
}

/// A year past 9999 is no year. chrono added the offsets of `DATE` to a first of the month in a year it held, so `DATE(10088,-827,-11476)` was a day of 9987;
/// the year argument is checked on its own now, and a string with such a year is not a date.
#[test]
fn a_year_past_9999_is_no_date_in_an_argument_or_a_string() {
    check_table(&vectors("a_year_past_9999_is_no_date_in_an_argument_or_a_string"));
}

/// A 60th second (a leap second, in a time a person or another program wrote) reads as the last second of its minute: jiff has no leap seconds, as Temporal has none.
/// chrono kept it and counted it, so 23:59:60 was the next midnight.
#[test]
fn a_leap_second_reads_as_the_last_second_of_the_minute() {
    assert_eq!(iso_to_serial("2026-03-07T23:59:60"), iso_to_serial("2026-03-07T23:59:59"));
    assert_eq!(iso_to_serial("2026-03-07T12:00:60.5"), iso_to_serial("2026-03-07T12:00:59.5"));
    assert!(iso_to_serial("2026-03-07T12:00:61").is_none(), "61 is no second");
}
