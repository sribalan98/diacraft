//! The simple values of attributes: numbers, truth values, points and boxes.

use crate::limits::MAX_COORDINATE;

/// A point of a layout, in points, y up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A box by its lower left and upper right corners: `llx,lly,urx,ury`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub low: Point,
    pub high: Point,
}

/// The decimal number `text` starts with, and the text after it: `30pt` is 30 and `pt`. White space before it is skipped. `None` when it starts with no number, or with one that is
/// not finite.
pub(crate) fn leading_number(text: &str) -> Option<(f64, &str)> {
    let text = text.trim_start_matches(|c: char| c.is_ascii_whitespace());
    let (number, rest) = text.split_at_checked(number_length(text.as_bytes()))?;
    let value: f64 = number.parse().ok()?;
    value.is_finite().then_some((value, rest))
}

/// The number `text` starts with, whatever follows it.
pub(crate) fn number(text: &str) -> Option<f64> {
    leading_number(text).map(|(value, _)| value)
}

/// The length of the decimal number `bytes` starts with, 0 when it starts with none: an optional sign, digits with at most one point among them, and an exponent when it has a digit.
pub(crate) fn number_length(bytes: &[u8]) -> usize {
    let sign = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let mantissa = digits_and_point(bytes.get(sign..).unwrap_or_default());
    if mantissa == 0 {
        return 0;
    }
    let end = sign.saturating_add(mantissa);
    let exponent = match bytes.get(end..) {
        Some([b'e' | b'E', b'+' | b'-', rest @ ..]) => (2, digits(rest)),
        Some([b'e' | b'E', rest @ ..]) => (1, digits(rest)),
        _ => (0, 0),
    };
    if exponent.1 == 0 { end } else { end.saturating_add(exponent.0).saturating_add(exponent.1) }
}

fn digits(bytes: &[u8]) -> usize {
    bytes.iter().take_while(|byte| byte.is_ascii_digit()).count()
}

/// The length of digits with at most one point among them, 0 when there is no digit.
fn digits_and_point(bytes: &[u8]) -> usize {
    let whole = digits(bytes);
    let fraction = match bytes.get(whole..) {
        Some([b'.', rest @ ..]) => Some(digits(rest)),
        _ => None,
    };
    match (whole, fraction) {
        (0, None | Some(0)) => 0,
        (whole, None) => whole,
        (whole, Some(fraction)) => whole.saturating_add(1).saturating_add(fraction),
    }
}

/// `true`, `yes` and whole numbers but 0 are true; `false`, `no` and 0 are false; anything else is neither.
pub(crate) fn boolean(text: &str) -> Option<bool> {
    let text = text.trim();
    if ["true", "yes"].iter().any(|word| text.eq_ignore_ascii_case(word)) {
        return Some(true);
    }
    if ["false", "no"].iter().any(|word| text.eq_ignore_ascii_case(word)) {
        return Some(false);
    }
    let whole = text.strip_prefix(['+', '-']).unwrap_or(text);
    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(whole.bytes().any(|byte| byte != b'0'))
}

/// A whole number that is a coordinate: one that is finite and within the limit.
fn coordinate(text: &str) -> Option<f64> {
    let text = text.trim();
    let whole = !text.is_empty() && number_length(text.as_bytes()) == text.len();
    let value: f64 = if whole { text.parse().ok()? } else { return None };
    (value.is_finite() && value.abs() <= MAX_COORDINATE).then_some(value)
}

/// A point `x,y`, or `x,y,z` whose height is not read, with an optional `!` after it.
pub(crate) fn point(text: &str) -> Option<Point> {
    let text = text.trim();
    let text = text.strip_suffix('!').unwrap_or(text);
    let mut parts = text.split(',');
    let point = Point { x: coordinate(parts.next()?)?, y: coordinate(parts.next()?)? };
    let height = parts.next().is_none_or(|z| coordinate(z).is_some());
    (height && parts.next().is_none()).then_some(point)
}

/// The box `text` says, `None` when it is none or its corners are the wrong way round.
pub(crate) fn bounds(text: &str) -> Option<Bounds> {
    let mut parts = text.split(',').map(coordinate);
    let mut next = || parts.next().flatten();
    let found = Bounds { low: Point { x: next()?, y: next()? }, high: Point { x: next()?, y: next()? } };
    let ordered = found.high.x >= found.low.x && found.high.y >= found.low.y;
    (ordered && parts.next().is_none()).then_some(found)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/value/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/dot/src/value/kani_proofs.rs"]
mod kani_proofs;
