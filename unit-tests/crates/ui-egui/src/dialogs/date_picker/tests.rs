use super::*;

fn date(y: i16, m: i8, d: i8) -> Date {
    Date::constant(y, m, d)
}

/// The calendar opens at the month of the value, with the day it holds and the time a pick keeps.
#[test]
fn a_value_opens_its_month_and_keeps_its_time() {
    assert_eq!(held("2026-11-29T00:00:00", Some("DATE")), Held { month: date(2026, 11, 1), day: Some(date(2026, 11, 29)), time: Time::midnight() });
    assert_eq!(held("2026-03-10T14:30:00", Some("DATE")).time, Time::constant(14, 30, 0, 0));
    // A time of day alone is day 0.
    let time_alone = held("1899-12-30T08:00:00", Some("DATE"));
    assert_eq!((time_alone.month, time_alone.day), (FIRST_MONTH, Some(FIRST_DAY)));
    // A number with the unit of a date, as a file may hold it: 1.5 is noon on 31 December 1899.
    assert_eq!(held("1.5", Some("DATE")), Held { month: FIRST_MONTH, day: Some(date(1899, 12, 31)), time: Time::constant(12, 0, 0, 0) });
}

/// A date never set, a value that is no date, and a value outside what the calendar holds.
#[test]
fn what_is_no_day_the_calendar_holds_opens_its_nearest_month() {
    assert_eq!(held("0", None), Held::NOTHING);
    assert_eq!(held("0", Some("")), Held::NOTHING);
    assert_eq!(held("", None), Held::NOTHING);
    assert_eq!(held("next week", Some("DATE")), Held::NOTHING);
    assert_eq!(held("next week", Some("STR")), Held::NOTHING);
    // Before day 0.
    let before = held("-400", Some("DATE"));
    assert_eq!((before.month, before.day), (FIRST_MONTH, Some(date(1898, 11, 25))));
    // Past the end of 9999, and past what jiff holds the other way.
    assert_eq!(held("3000000", Some("DATE")).month, LAST_MONTH);
    assert_eq!(held("1e300", Some("DATE")).month, LAST_MONTH);
    assert_eq!(held("-1e300", Some("DATE")).month, FIRST_MONTH);
}

/// 42 days, six whole weeks from the first day of the week on or before the 1st.
#[test]
fn the_grid_is_six_weeks_from_the_first_day_of_the_week() {
    let sunday = grid(date(2026, 3, 1), Weekday::Sunday);
    assert_eq!((sunday[0], sunday[41]), (Some(date(2026, 3, 1)), Some(date(2026, 4, 11))));
    let monday = grid(date(2026, 3, 1), Weekday::Monday);
    assert_eq!((monday[0], monday[41]), (Some(date(2026, 2, 23)), Some(date(2026, 4, 5))));
    let saturday = grid(date(2026, 3, 1), Weekday::Saturday);
    assert_eq!(saturday[0], Some(date(2026, 2, 28)));
    for start in [Weekday::Monday, Weekday::Wednesday, Weekday::Sunday] {
        for month in [FIRST_MONTH, date(2000, 2, 1), date(2026, 11, 1)] {
            let days = grid(month, start);
            assert_eq!(days.len(), 42);
            assert_eq!(days[0].map(|d| d.weekday()), Some(start));
            assert!(days[0].is_some_and(|d| d <= month), "the grid starts on or before the 1st");
            assert!(days.windows(2).all(|w| w[0].and_then(|d| d.tomorrow().ok()) == w[1]), "one day after the other");
        }
    }
    // The last month a date holds has days past the end of it, which are no dates.
    let last = grid(LAST_MONTH, Weekday::Monday);
    assert_eq!(last.iter().flatten().last(), Some(&date(9999, 12, 31)));
    assert!(last[41].is_none());
}

#[test]
fn the_calendar_goes_from_december_1899_to_december_9999() {
    assert_eq!(month_turned(FIRST_MONTH, -1), None);
    assert_eq!(month_turned(date(1900, 1, 1), -1), Some(FIRST_MONTH));
    assert_eq!(month_turned(LAST_MONTH, 1), None);
    assert_eq!(month_turned(date(2026, 12, 1), 1), Some(date(2027, 1, 1)));
    assert_eq!(month_turned(date(2027, 1, 1), -1), Some(date(2026, 12, 1)));
}

/// Dates are said in words, and the headers follow the first day of the week.
#[test]
fn dates_are_in_words_and_the_headers_start_on_the_first_day() {
    assert_eq!(month_words(date(2026, 3, 1)), "March 2026");
    assert_eq!(day_words(date(2026, 3, 12)), "Thursday, March 12, 2026");
    assert_eq!(day_words(date(1899, 12, 2)), "Saturday, December 2, 1899");
    let headers = |start| (0..7).map(|n| weekday_column(start, n).0).collect::<Vec<_>>();
    assert_eq!(headers(Weekday::Monday), ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]);
    assert_eq!(headers(Weekday::Sunday), ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]);
    assert_eq!(headers(Weekday::Saturday), ["Sa", "Su", "Mo", "Tu", "We", "Th", "Fr"]);
    assert_eq!(picked_value(date(2026, 3, 12), Time::constant(14, 30, 0, 0)).as_deref(), Some("2026-03-12T14:30:00"));
}
