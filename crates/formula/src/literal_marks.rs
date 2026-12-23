//! Whether a quote ends a degrees literal or opens a string or a quoted name.
//!
//! A formula reads `"` and `'` as the delimiters of a text and a quoted name, and also as the seconds and minute marks of a
//! degrees literal (`10°15'30"`). A scanner that looks for references in the text must tell them
//! apart. [`ends_degrees_literal`] gives the parser's rule for one quote, checking every byte of the literal before it.

use crate::parser::WORD_OPERATORS;

/// The longest text of one number, as the parser reads it.
const MAX_NUMBER_TEXT: usize = 1024;
/// The most digits in the numerator or the denominator of a mixed number, as the parser reads it.
const MAX_FRACTION_DIGITS: usize = 15;

/// Whether the `'` or `"` at `at` in `bytes` is the minute or seconds mark of a degrees literal, as the parser reads one:
/// a number, optional white space and `°`, then a plain number (digits, and an optional point and digits) before `'`, and a
/// plain number before `"` either after that `'` or straight after `°` (`10°15'`, `10.25°15'`, `10°15'30"`, `10°30"`).
/// `false` when `at` is past the bytes, is not at a quote, or the bytes before it are not a degrees literal the parser reads.
pub fn ends_degrees_literal(bytes: &[u8], at: usize) -> bool {
    match bytes.get(at) {
        Some(b'\'') => minute_mark(bytes, at),
        Some(b'"') => seconds_mark(bytes, at),
        _ => false,
    }
}

/// Whether the `'` at `at` ends the minutes of a degrees literal.
fn minute_mark(bytes: &[u8], at: usize) -> bool {
    let Some(minutes_start) = plain_number_start(bytes, at) else { return false };
    degrees_before_part(bytes, minutes_start)
}

/// Whether the `"` at `at` ends the seconds of a degrees literal, after its minutes or straight after its degrees.
fn seconds_mark(bytes: &[u8], at: usize) -> bool {
    let Some(seconds_start) = plain_number_start(bytes, at) else { return false };
    if seconds_start > 0
        && bytes.get(seconds_start - 1) == Some(&b'\'')
        && let Some(minutes_start) = plain_number_start(bytes, seconds_start - 1)
        && degrees_before_part(bytes, minutes_start)
    {
        return true;
    }
    degrees_before_part(bytes, seconds_start)
}

/// Whether a plain number ending at `part_start` is preceded by `°` and the degrees number before it.
fn degrees_before_part(bytes: &[u8], part_start: usize) -> bool {
    let Some(degree) = part_start.checked_sub(2) else { return false };
    if bytes.get(degree..part_start) != Some(&[0xC2, 0xB0]) {
        return false;
    }
    let number_end = trim_white_end(bytes, degree);
    number_start(bytes, number_end).is_some_and(|start| at_number_start(bytes, start))
}

/// The start of the plain number that ends at `end`: digits, and an optional point and digits after them.
fn plain_number_start(bytes: &[u8], end: usize) -> Option<usize> {
    if end == 0 || end > bytes.len() {
        return None;
    }
    let start = match *bytes.get(end - 1)? {
        b'.' => {
            let dot = end - 1;
            let integer = digits_start(bytes, dot);
            if integer == dot {
                return None;
            }
            integer
        }
        b if b.is_ascii_digit() => {
            let fraction = digits_start(bytes, end);
            if fraction == 0 || bytes.get(fraction - 1) != Some(&b'.') {
                fraction
            } else {
                let dot = fraction - 1;
                let integer = digits_start(bytes, dot);
                if integer == dot {
                    return None;
                }
                integer
            }
        }
        _ => return None,
    };
    if end.checked_sub(start)? > MAX_NUMBER_TEXT {
        return None;
    }
    number_value(bytes.get(start..end)?)?;
    Some(start)
}

/// The start of the number that ends at `end`: a mixed number, or a number with an optional point and exponent.
fn number_start(bytes: &[u8], end: usize) -> Option<usize> {
    if end > bytes.len() {
        return None;
    }
    mixed_fraction_start(bytes, end).or_else(|| primary_number_start(bytes, end))
}

/// The start of a mixed number (`5 1/2`) that ends at `end`, by the parser's rule.
fn mixed_fraction_start(bytes: &[u8], end: usize) -> Option<usize> {
    let denominator_start = digits_start(bytes, end);
    let denominator = bytes.get(denominator_start..end)?;
    if denominator.is_empty() || denominator.len() > MAX_FRACTION_DIGITS {
        return None;
    }
    if denominator_start == 0 || bytes.get(denominator_start - 1) != Some(&b'/') {
        return None;
    }
    let slash = denominator_start - 1;
    let numerator_start = digits_start(bytes, slash);
    let numerator = bytes.get(numerator_start..slash)?;
    if numerator.is_empty() || numerator.len() > MAX_FRACTION_DIGITS {
        return None;
    }
    let mut blanks_start = numerator_start;
    while blanks_start > 0 && matches!(bytes.get(blanks_start - 1), Some(b' ' | b'\t')) {
        blanks_start -= 1;
    }
    if blanks_start == numerator_start {
        return None;
    }
    let whole_start = digits_start(bytes, blanks_start);
    let whole = bytes.get(whole_start..blanks_start)?;
    if whole.is_empty() || whole.len() > MAX_NUMBER_TEXT {
        return None;
    }
    number_value(whole)?;
    number_value(numerator)?;
    if number_value(denominator)? == 0.0 {
        return None;
    }
    Some(whole_start)
}

/// The start of a number with an optional point and exponent ending at `end`, by the parser's rule.
fn primary_number_start(bytes: &[u8], end: usize) -> Option<usize> {
    let mut mantissa_end = end;
    let digits = digits_start(bytes, end);
    if digits < end {
        let before = digits.checked_sub(1).and_then(|at| bytes.get(at)).copied();
        if matches!(before, Some(b'e' | b'E')) {
            mantissa_end = digits - 1;
        } else if matches!(before, Some(b'+' | b'-')) && digits >= 2 && matches!(bytes.get(digits - 2), Some(b'e' | b'E')) {
            mantissa_end = digits - 2;
        }
    }
    let start = mantissa_start(bytes, mantissa_end)?;
    if end.checked_sub(start)? > MAX_NUMBER_TEXT {
        return None;
    }
    number_value(bytes.get(start..end)?)?;
    Some(start)
}

/// The start of the significand (digits with an optional point and digits) that ends at `end`.
fn mantissa_start(bytes: &[u8], end: usize) -> Option<usize> {
    let last = *bytes.get(end.checked_sub(1)?)?;
    if last == b'.' {
        let dot = end - 1;
        let integer = digits_start(bytes, dot);
        return (integer < dot).then_some(integer);
    }
    if !last.is_ascii_digit() {
        return None;
    }
    let fraction = digits_start(bytes, end);
    if fraction > 0 && bytes.get(fraction - 1) == Some(&b'.') {
        let dot = fraction - 1;
        let integer = digits_start(bytes, dot);
        Some(if integer < dot { integer } else { dot })
    } else {
        Some(fraction)
    }
}

/// The start of the run of ASCII digits that ends at `end`.
fn digits_start(bytes: &[u8], end: usize) -> usize {
    let mut start = end.min(bytes.len());
    while start > 0 && bytes.get(start - 1).is_some_and(|b| b.is_ascii_digit()) {
        start -= 1;
    }
    start
}

/// The number the ASCII text holds, when it parses to a finite double.
fn number_value(text: &[u8]) -> Option<f64> {
    std::str::from_utf8(text).ok()?.parse::<f64>().ok().filter(|value| value.is_finite())
}

/// Whether nothing right before `at` joins a number that starts there to a name or another number. A `_` that ends one of the parser's
/// underscored operators joins it to nothing: `_GT_10°15'` is an operator and a degrees literal.
fn at_number_start(bytes: &[u8], at: usize) -> bool {
    match previous_char(bytes, at) {
        None => true,
        Some(('_', _)) => ends_underscored_operator(bytes, at),
        Some((ch, _)) => !(ch.is_alphanumeric() || matches!(ch, '.' | '\'' | '"' | '°')),
    }
}

/// Whether the bytes before `at` end in an underscored operator (`_LT_` to `_NE_`, in any case).
///
/// What stands before the operator is not looked at. In a formula that parses, a `_GT_` right before a number is the operator: a name that
/// ran on would take the digits too, and nothing but a number can be followed by `°`.
fn ends_underscored_operator(bytes: &[u8], at: usize) -> bool {
    WORD_OPERATORS.iter().filter(|(word, _)| word.starts_with('_')).any(|(word, _)| {
        at.checked_sub(word.len()).and_then(|start| bytes.get(start..at)).is_some_and(|before| before.eq_ignore_ascii_case(word.as_bytes()))
    })
}

/// The white space the parser trims between a number and `°`, taken off the end of `end`.
fn trim_white_end(bytes: &[u8], mut end: usize) -> usize {
    while let Some((ch, start)) = previous_char(bytes, end) {
        if !ch.is_whitespace() {
            break;
        }
        end = start;
    }
    end
}

/// The character that ends at `end`, and where it starts.
fn previous_char(bytes: &[u8], end: usize) -> Option<(char, usize)> {
    for len in 1..=4.min(end) {
        let start = end - len;
        let Some(part) = bytes.get(start..end) else { continue };
        if let Ok(text) = std::str::from_utf8(part) {
            let mut chars = text.chars();
            if let Some(ch) = chars.next()
                && chars.next().is_none()
            {
                return Some((ch, start));
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/formula/src/literal_marks/tests.rs"]
mod tests;
