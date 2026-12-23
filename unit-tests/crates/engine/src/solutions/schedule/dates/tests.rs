use super::*;

#[test]
fn serials_are_whole_days_from_the_end_of_1899() {
    assert_eq!(serial(Date::constant(1899, 12, 31)), 1.0);
    assert_eq!(serial(Date::constant(2026, 11, 1)), 46327.0);
    assert_eq!(date_of(46356.0), Some(Date::constant(2026, 11, 30)));
    assert_eq!(date_of(f64::NAN), None);
}

#[test]
fn february_2028_has_29_days_and_begins_on_a_tuesday() {
    let first = Date::constant(2028, 2, 1);
    assert_eq!(days_in_month(first), 29);
    assert_eq!(weekday_index(first), 1);
    assert_eq!(column(first, 0), 1, "the second column of a week from Monday");
    assert_eq!(column(first, 6), 2, "the third column of a week from Sunday");
}

#[test]
fn begin_week_on_numbers_go_both_ways() {
    for first in 0..7 {
        assert_eq!(weekday_named(&begin_week_on(first).to_string()), Some(first));
    }
    assert_eq!(weekday_named("2"), Some(0), "2 is Monday");
    assert_eq!(weekday_named("sunday"), Some(6));
}

#[test]
fn today_reads_the_clock_in_utc() {
    assert_eq!(today(Some(0)), Some(Date::constant(1970, 1, 1)));
    assert_eq!(today(Some(1_827_619_200)), Some(Date::constant(2027, 12, 1)));
    assert_eq!(today(None), None);
}

#[test]
fn a_clock_past_the_calendar_gives_no_date() {
    for now in [99_999_999_999_999, i64::MAX, i64::MIN] {
        assert_eq!(today(Some(now)), None, "{now} seconds");
    }
}
