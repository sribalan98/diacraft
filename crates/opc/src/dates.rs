//! Which texts the property parts may hold as a date: the forms XML Schema gives a date and time, and the shorter ones the creation date may have.
//!
//! A date is judged as it is and never rewritten. One that no schema takes would make the whole part invalid.

use jiff::civil::Date;

/// How much of a date and time a text states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Year,
    Month,
    Day,
    Time,
}

/// Whether `text` is a date and time of XML Schema (`xs:dateTime`): `2026-11-20T08:00:00Z`, with or without a fraction and a time zone.
pub fn is_date_time(text: &str) -> bool {
    form(text) == Some(Form::Time)
}

/// Whether `text` is a date as `dcterms:W3CDTF` has it: a year, a year and a month, a day, or a date and time.
pub fn is_w3cdtf(text: &str) -> bool {
    form(text).is_some()
}

fn form(text: &str) -> Option<Form> {
    let (year, rest) = year(text.trim_matches([' ', '\t', '\n', '\r']))?;
    if is_zone(rest) {
        return Some(Form::Year);
    }
    let (month, rest) = two_digits(rest, '-')?;
    Date::new(year, month, 1).ok()?;
    if is_zone(rest) {
        return Some(Form::Month);
    }
    let (day, rest) = two_digits(rest, '-')?;
    Date::new(year, month, day).ok()?;
    if is_zone(rest) {
        return Some(Form::Day);
    }
    let (hour, rest) = two_digits(rest, 'T')?;
    let (minute, rest) = two_digits(rest, ':')?;
    let (second, rest) = two_digits(rest, ':')?;
    let (fraction, rest) = fraction(rest)?;
    let midnight = hour == 24 && minute == 0 && second == 0 && fraction.bytes().all(|b| b == b'0');
    (is_zone(rest) && (midnight || (hour < 24 && minute < 60 && second < 60))).then_some(Form::Time)
}

/// The year `text` starts with, and what follows. The year is given as one of 2000 to 2399 with the same days: the calendar repeats every 400 years, and a schema's year may be of any
/// length.
fn year(text: &str) -> Option<(i16, &str)> {
    let text = text.strip_prefix('-').unwrap_or(text);
    let (digits, rest) = text.split_at_checked(text.bytes().take_while(u8::is_ascii_digit).count())?;
    // Four digits or more, with no zero in front of more than four, and no year 0.
    if digits.len() < 4 || (digits.len() > 4 && digits.starts_with('0')) || digits.bytes().all(|b| b == b'0') {
        return None;
    }
    let in_cycle = digits.bytes().fold(0_i16, |year, digit| (year * 10 + i16::from(digit - b'0')) % 400);
    Some((2000 + in_cycle, rest))
}

/// The number of the two digits after `lead`, and what follows.
fn two_digits(text: &str, lead: char) -> Option<(i8, &str)> {
    let (digits, rest) = text.strip_prefix(lead)?.split_at_checked(2)?;
    if digits.bytes().all(|b| b.is_ascii_digit()) { Some((digits.parse().ok()?, rest)) } else { None }
}

/// The digits of a fraction of a second, none when there is no point, and what follows.
fn fraction(text: &str) -> Option<(&str, &str)> {
    let Some(text) = text.strip_prefix('.') else { return Some(("", text)) };
    let (digits, rest) = text.split_at_checked(text.bytes().take_while(u8::is_ascii_digit).count())?;
    (!digits.is_empty()).then_some((digits, rest))
}

/// Whether `text` is nothing or a time zone, and nothing after it: `Z`, or up to 14 hours either way.
fn is_zone(text: &str) -> bool {
    if matches!(text, "" | "Z") {
        return true;
    }
    let offset = two_digits(text, '+').or_else(|| two_digits(text, '-'));
    let Some((hours, (minutes, ""))) = offset.and_then(|(hours, rest)| Some((hours, two_digits(rest, ':')?))) else { return false };
    minutes < 60 && (hours < 14 || (hours == 14 && minutes == 0))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/opc/src/dates/tests.rs"]
mod tests;
