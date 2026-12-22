//! Dates in a table: which number formats of a workbook show a date and what date a serial number stands for, and the ISO 8601 forms a text file writes.
//! Every date is worked out by `jiff`.

use jiff::SignedDuration;
use jiff::civil::{DateTime, date};

/// What a cell style's number format says a serial number is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DateStyle {
    /// A time of day, a duration or a plain number: read as the number.
    Never,
    /// A date in one language and a time of day in another, so a date only from serial 1; below it, the number.
    FromOne,
    /// A date.
    Always,
}

/// What a built-in number format (ECMA-376 Part 1 §18.8.30) says a serial number is. 14 to 17 (`mm-dd-yy` to `mmm-yy`), 22 (`m/d/yy h:mm`), the East Asian dates
/// 27 to 31, 36, 50, 51, 54, 57 and 58, and the Thai dates 71 to 74, 77 and 81 show a date. Of the East Asian time formats, 34, 35, 52, 53, 55 and 56 are a date in one
/// language, so they show one from serial 1. The rest, among them 18 to 21 and 45 to 47, are times of day or durations and are read as numbers.
pub(crate) fn builtin_is_date(id: u32) -> DateStyle {
    match id {
        14..=17 | 22 | 27..=31 | 36 | 50 | 51 | 54 | 57 | 58 | 71..=74 | 77 | 81 => DateStyle::Always,
        34 | 35 | 52 | 53 | 55 | 56 => DateStyle::FromOne,
        _ => DateStyle::Never,
    }
}

/// Whether a format code shows a date: it holds a `y`, a `d`, or an `m` that is a month, outside quoted text, brackets and escaped characters. An `m` of one or two letters is a
/// minute when an hour comes before it (`h:mm`, `[h]:mm`) or a second after it (`mm:ss`).
pub(crate) fn code_is_date(code: &str) -> bool {
    let bytes = code.as_bytes();
    let mut at = 0;
    let mut after_hour = false;
    // An `m` that no hour came before: it is a month unless a second follows.
    let mut month = false;
    while let Some(&byte) = bytes.get(at) {
        let rest = bytes.get(at..).unwrap_or_default();
        let starts = |word: &[u8]| rest.get(..word.len()).is_some_and(|head| head.eq_ignore_ascii_case(word));
        let mut step = 1;
        match byte.to_ascii_lowercase() {
            b'"' => step = closing(rest, b'"'),
            // The next character is literal text, the width of a space, or the one that fills the column.
            b'\\' | b'_' | b'*' => step = 2,
            b'[' => {
                step = closing(rest, b']');
                // `[h]` is an elapsed hour and counts as one; a colour or a locale (`[Red]`, `[$-409]`) says nothing.
                let inside = rest.get(1..step.saturating_sub(1)).unwrap_or_default();
                if !inside.is_empty() && inside.iter().all(|b| b.eq_ignore_ascii_case(&b'h')) {
                    after_hour = true;
                }
            }
            // The `M` of a twelve-hour clock is neither a month nor a minute.
            b'a' if starts(b"am/pm") => step = 5,
            b'a' if starts(b"a/p") => step = 3,
            b'y' | b'd' => return true,
            b'h' => {
                if month {
                    return true;
                }
                after_hour = true;
            }
            b's' => {
                month = false;
                after_hour = false;
            }
            b'm' => {
                step = rest.iter().take_while(|b| b.eq_ignore_ascii_case(&b'm')).count();
                // Three or more letters name the month.
                if month || step > 2 {
                    return true;
                }
                month = !after_hour;
                after_hour = false;
            }
            _ => {}
        }
        at = at.saturating_add(step.max(1));
    }
    month
}

/// The length of the run of `rest` up to and including the next `end` after its first byte, or all of it.
fn closing(rest: &[u8], end: u8) -> usize {
    rest.iter().skip(1).position(|&b| b == end).map_or(rest.len(), |i| i + 2)
}

/// The date a serial number of a workbook stands for, to the second: days from 1899-12-30 (the 1900 date system) or from 1904-01-01, the fraction the time of day. In a
/// workbook of the transitional form the 1900 system counts 1900 as a leap year: serials 1 to 59 are a day later, 60 reads as 1900-02-28, and a serial below 1 is the
/// number. A workbook of the strict form keeps the base. `None` for a number outside 0001-01-01 to 9999-12-31, which is then read as the number.
pub(crate) fn serial_date(serial: f64, from_1904: bool, transitional: bool) -> Option<String> {
    // Far past either end of the calendar, and small enough that the seconds are exact. A NaN is outside every range.
    if !(-4_000_000.0..=4_000_000.0).contains(&serial) {
        return None;
    }
    let base = if from_1904 {
        date(1904, 1, 1)
    } else if transitional {
        // A time alone is below the first day.
        if serial < 1.0 {
            return None;
        }
        // The 1900 leap year shifts the days before the day that never was.
        if serial < 60.0 { date(1899, 12, 31) } else { date(1899, 12, 30) }
    } else {
        date(1899, 12, 30)
    };
    let seconds = (serial * 86_400.0).round() as i64;
    let when = base.at(0, 0, 0, 0).checked_add(SignedDuration::from_secs(seconds)).ok()?;
    (when.year() >= 1).then(|| iso(when))
}

/// A date and time as a data set keeps it: `YYYY-MM-DDThh:mm:ss`.
pub(crate) fn iso(when: DateTime) -> String {
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", when.year(), when.month(), when.day(), when.hour(), when.minute(), when.second())
}

/// `YYYY-MM-DD` or `YYYY-MM-DDThh:mm[:ss]`, a day and a time the calendar has: the forms a text file writes a date in.
pub(crate) fn iso_date(text: &str) -> Option<DateTime> {
    let form: &[u8] = match text.len() {
        10 => b"0000-00-00",
        16 => b"0000-00-00T00:00",
        19 => b"0000-00-00T00:00:00",
        _ => return None,
    };
    if !text.bytes().zip(form).all(|(byte, &want)| if want == b'0' { byte.is_ascii_digit() } else { byte == want }) {
        return None;
    }
    let number = |from: usize, to: usize| text.get(from..to).map_or(Some(0), |s| s.parse::<i16>().ok());
    let part = |from: usize| number(from, from + 2).and_then(|n| i8::try_from(n).ok());
    let year = number(0, 4).filter(|y| *y >= 1)?;
    DateTime::new(year, part(5)?, part(8)?, part(11)?, part(14)?, part(17)?, 0).ok()
}

/// The date of a workbook's `d` cell: an ISO 8601 form, whose fraction of a second and `Z` are dropped.
pub(crate) fn stored_date(text: &str) -> Option<DateTime> {
    let text = text.trim();
    let text = text.strip_suffix('Z').unwrap_or(text);
    let whole = match text.split_once('.') {
        Some((whole, fraction)) if whole.len() == 19 && fraction.bytes().all(|b| b.is_ascii_digit()) => whole,
        _ => text,
    };
    iso_date(whole)
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/data/src/dates/kani_proofs.rs"]
mod kani_proofs;
