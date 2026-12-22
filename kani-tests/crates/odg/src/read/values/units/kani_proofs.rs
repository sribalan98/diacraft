//! Kani proofs of the two lexical profiles of the stated date and time fields.

use super::{three_numbers, without_zone};

// Construct a known-length ASCII str directly, without making UTF-8 decoding or
// heap allocation part of the property. Each digit is still independently symbolic.
macro_rules! ascii {
    ($($b:expr),+) => { [$(std::ascii::Char::from_u8($b).unwrap()),+] };
}

/// All ten digits without assuming away any input. The two branches produce
/// 8..=9 and 0..=7 respectively, so separator comparisons simplify in CBMC.
fn digit() -> u8 {
    let bits: u8 = kani::any();
    if kani::any() { 8 | (bits & 1) } else { bits & 7 }
}

fn pair(a: u8, b: u8) -> i16 {
    10 * i16::from(a) + i16::from(b)
}

#[kani::proof]
#[kani::unwind(6)]
fn field_date_groups_match_decimal_positions() {
    let [a, b, c, d, e, f, g, h] = [digit(), digit(), digit(), digit(), digit(), digit(), digit(), digit()];
    let bytes = ascii!(b'0' | a, b'0' | b, b'0' | c, b'0' | d, b'-', b'0' | e, b'0' | f, b'-', b'0' | g, b'0' | h);
    let [year, month, day] = three_numbers(bytes.as_str(), '-', [4, 2, 2]).unwrap();
    assert!(year == 100 * pair(a, b) + pair(c, d) && month == pair(e, f) && day == pair(g, h));
    assert!((0..=9999).contains(&year) && i8::try_from(month).is_ok() && i8::try_from(day).is_ok());
    kani::cover!(year == 9999 && month == 99 && day == 99, "maximum lexical values");
    kani::cover!(year == 0 && month == 0 && day == 0, "all zeros");
}

#[kani::proof]
#[kani::unwind(4)]
fn field_time_groups_match_decimal_positions() {
    let [a, b, c, d, e, f] = [digit(), digit(), digit(), digit(), digit(), digit()];
    let bytes = ascii!(b'0' | a, b'0' | b, b':', b'0' | c, b'0' | d, b':', b'0' | e, b'0' | f);
    let [hour, minute, second] = three_numbers(bytes.as_str(), ':', [2, 2, 2]).unwrap();
    assert!(hour == pair(a, b) && minute == pair(c, d) && second == pair(e, f));
    assert!(i8::try_from(hour).is_ok() && i8::try_from(minute).is_ok() && i8::try_from(second).is_ok());
    kani::cover!(hour == 99 && minute == 99 && second == 99, "maximum lexical values");
    kani::cover!(hour == 0 && minute == 0 && second == 0, "midnight");
}

#[kani::proof]
#[kani::unwind(7)]
fn field_five_digits_require_a_representable_integer() {
    let [a, b, c, d, e] = [digit(), digit(), digit(), digit(), digit()];
    let bytes = ascii!(b'0' | a, b'0' | b, b'0' | c, b'0' | d, b'0' | e, b'-', b'0', b'1', b'-', b'3', b'1');
    let value = 10_000 * i32::from(a) + 1000 * i32::from(b) + 100 * i32::from(c) + 10 * i32::from(d) + i32::from(e);
    let got = three_numbers(bytes.as_str(), '-', [5, 2, 2]);
    if let Ok(expected) = i16::try_from(value) {
        let [wide, month, day] = got.unwrap();
        assert!(wide == expected && month == 1 && day == 31);
        kani::cover!(expected == i16::MAX, "32767 is accepted");
    } else {
        assert!(got.is_none());
        kani::cover!(value == 32768, "32768 is rejected");
        kani::cover!(value == 99999, "maximum five-digit value is rejected");
    }
}

/// Every single ASCII replacement of the last byte, including a sign, separator,
/// whitespace or NUL. The real parser still has to distinguish all ten digits.
#[kani::proof]
#[kani::unwind(6)]
fn field_clock_rejects_any_nondigit_in_the_last_position() {
    let last = kani::any::<u8>() & 0x7f;
    let bytes = ascii!(b'1', b'2', b':', b'3', b'4', b':', b'5', last);
    let got = three_numbers(bytes.as_str(), ':', [2, 2, 2]);
    if last.is_ascii_digit() {
        let [hour, minute, second] = got.unwrap();
        assert!(hour == 12 && minute == 34 && second == 50 + i16::from(last - b'0'));
        kani::cover!(last == b'9', "a digit is accepted");
    } else {
        assert!(got.is_none());
        kani::cover!(last == b'+', "a sign in the field");
        kani::cover!(last == b':', "a misplaced separator");
        kani::cover!(last == 0, "an embedded NUL");
    }
}

#[kani::proof]
#[kani::unwind(7)]
fn field_date_rejects_wrong_widths_and_separators() {
    assert!(three_numbers("123-01-01", '-', [4, 2, 2]).is_none());
    assert!(three_numbers("1234-0-101", '-', [4, 2, 2]).is_none());
    assert!(three_numbers("-123-01-01", '-', [4, 2, 2]).is_none());
    assert!(three_numbers("1234-01", '-', [4, 2, 2]).is_none());
    assert!(three_numbers("1234-01-01-", '-', [4, 2, 2]).is_none());
}

#[kani::proof]
#[kani::unwind(6)]
fn field_time_rejects_nondigits_and_wrong_groups() {
    assert!(three_numbers("00:+1:00", ':', [2, 2, 2]).is_none());
    assert!(three_numbers("00:é:00", ':', [2, 2, 2]).is_none());
    assert!(three_numbers("0:000:00", ':', [2, 2, 2]).is_none());
    assert!(three_numbers("00::00", ':', [2, 2, 2]).is_none());
    assert!(three_numbers("00:01:02:03", ':', [2, 2, 2]).is_none());
}

/// Compose the shipped parser, checked narrowing and real civil constructor as
/// `date_time` does. Its `.ok()?` rejects this error before formatting. The proof
/// observes the discriminant and omits destruction of the unused diagnostic.
#[kani::proof]
#[kani::unwind(16)]
fn field_calendar_rejects_a_nonexistent_day() {
    let [year, month, day] = three_numbers("1900-02-29", '-', [4, 2, 2]).unwrap();
    let checked = jiff::civil::Date::new(year, i8::try_from(month).unwrap(), i8::try_from(day).unwrap());
    assert!(checked.is_err());
    std::mem::forget(checked);
}

#[kani::proof]
#[kani::unwind(16)]
fn field_clock_rejects_an_invalid_hour() {
    let [hour, minute, second] = three_numbers("24:00:00", ':', [2, 2, 2]).unwrap();
    let checked = jiff::civil::Time::new(i8::try_from(hour).unwrap(), i8::try_from(minute).unwrap(), i8::try_from(second).unwrap(), 0);
    assert!(checked.is_err());
    std::mem::forget(checked);
}

/// Seven-byte spellings across all trailing-zone outcomes, with arbitrary ASCII
/// sign/designator bytes. Compare the returned prefix to the expected end.
#[kani::proof]
#[kani::unwind(9)]
fn field_zone_returns_a_prefix_of_the_input() {
    let marker = kani::any::<u8>();
    let last = kani::any::<u8>();
    kani::assume(marker.is_ascii() && last.is_ascii());
    let bytes = [b'x', marker, b'0', b'1', b':', b'3', last];
    let text = std::str::from_utf8(&bytes).unwrap();
    let local = without_zone(text);
    let end = if last == b'Z' {
        6
    } else if matches!(marker, b'+' | b'-') && last.is_ascii_digit() {
        1
    } else {
        7
    };
    assert_eq!(Some(local), text.get(..end));
    kani::cover!(end == 7, "keep an unzoned spelling");
    kani::cover!(end == 6, "remove the UTC designator");
    kani::cover!(end == 1, "remove a signed offset");
}
