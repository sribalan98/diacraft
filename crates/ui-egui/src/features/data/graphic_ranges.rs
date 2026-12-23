//! The four ranges a new Color by Value item of ranges starts with (`docs/commands/data.md`
//!
//! * **Span**: it runs from the smaller of 0 and the field's smallest number on the shapes to the larger of 0 and its largest, each end
//!   rounded away from 0 to its first significant digit (63 gives 70, 250 gives 300, 1234 gives 2000, -33 gives -40; 0.9, 40 and -30 stay), in four
//!   equal parts, the highest first (-40, -12 and -5 give -40 to 0). A field that
//!   holds no number but 0, or none, has the span 0 to 100 (DiaCraft's rule, not read).
//! * **Exact quarters**: the work is in decimal digits, never in binary floating point, which would turn 0.07 into 0.08 (rounding up at its first digit),
//!   0.3 into 0.30000000000000004 and three quarters of 0.3 into 0.22499999999999998. Each bound is the shortest decimal text of the exact quarter:
//!   0.225, 0.45 and 0.675 for 0.9; 22.5, 5 and -12.5 for -30 to 40. **Hostile input**: [`MOST_CHARS`] and [`HIGHEST_PLACE`].

use diacraft_calc::parse_decimal;

/// The largest place an end is kept at, and the smallest.
const HIGHEST_PLACE: i32 = 15;
const LOWEST_PLACE: i32 = -15;
/// The longest text of a value that is looked at.
const MOST_CHARS: usize = 4_096;
/// The sums are in units of 10^-17: the smallest end, 10^-15, is 100 of them, so a quarter of any span is a whole number of them.
const UNIT_PLACE: i32 = 17;
/// One whole in those units.
const WHOLE: i128 = 100_000_000_000_000_000;

/// The size of a number that is not 0: the place of its first significant digit (2 for 250, -1 for 0.9) and its significant digits, the first not 0 and the last not 0. The derived
/// order, place first and then the digits, puts the larger size last.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Size {
    place: i32,
    digits: Vec<u8>,
}

/// The sign (true for a number below 0) and size of the number a text holds; `None` for a text that is no finite number and for 0.
fn read(text: &str) -> Option<(bool, Size)> {
    if text.len() > MOST_CHARS {
        return None;
    }
    parse_decimal(text)?;
    let t = text.trim_matches(|c: char| c.is_ascii_whitespace());
    let (negative, t) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let (mantissa, exponent) = match t.find(['e', 'E']) {
        Some(at) => (t.get(..at)?, t.get(at.checked_add(1)?..)?),
        None => (t, ""),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all: Vec<u8> = whole.bytes().chain(fraction.bytes()).map(|b| b.wrapping_sub(b'0')).collect();
    let first = all.iter().position(|d| *d != 0)?;
    let mut digits: Vec<u8> = all.get(first..)?.to_vec();
    while digits.last() == Some(&0) {
        digits.pop();
    }
    // The first digit stands `whole.len() - 1 - first` places above the units; the exponent moves it further.
    let place = i32::try_from(whole.len()).ok()?.checked_sub(1)?.checked_sub(i32::try_from(first).ok()?)?.saturating_add(exponent_of(exponent));
    Some((negative, Size { place, digits }))
}

/// The value of the exponent text of a number, a sign and digits or none, held between -100000 and 100000: a shift of that many places is past the ends that are kept.
fn exponent_of(text: &str) -> i32 {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let magnitude = digits.bytes().fold(0_i32, |sum, b| sum.saturating_mul(10).saturating_add(i32::from(b.wrapping_sub(b'0'))).min(100_000));
    if negative { -magnitude } else { magnitude }
}

/// 10 to the power `place`, in units of 10^-17; `None` outside the places the ends are kept at.
fn power(place: i32) -> Option<i128> {
    let exponent = u32::try_from(place.checked_add(UNIT_PLACE)?).ok()?;
    10_i128.checked_pow(exponent)
}

/// The end `size` gives, rounded away from 0 at its first significant digit, in units of 10^-17: a size of one significant digit stays as it is, and one of more goes up by one at that
/// digit (63 to 70, 91 to 100).
fn end_of(size: &Size) -> Option<i128> {
    let first = *size.digits.first()?;
    let (digit, place) = match (size.digits.len() > 1, first) {
        (false, _) => (first, size.place),
        (true, 9) => (1, size.place.saturating_add(1)),
        (true, _) => (first.saturating_add(1), size.place),
    };
    let (digit, place) = if place > HIGHEST_PLACE {
        (1, HIGHEST_PLACE)
    } else if place < LOWEST_PLACE {
        (1, LOWEST_PLACE)
    } else {
        (digit, place)
    };
    i128::from(digit).checked_mul(power(place)?)
}

/// The text of a number held in units of 10^-17: its shortest decimal, with no sign for 0.
fn text_of(units: i128) -> String {
    let magnitude = units.unsigned_abs();
    let one = WHOLE.unsigned_abs();
    let (whole, part) = (magnitude / one, magnitude % one);
    let mut out = String::new();
    if units < 0 {
        out.push('-');
    }
    out.push_str(&whole.to_string());
    if part != 0 {
        out.push('.');
        out.push_str(format!("{part:017}").trim_end_matches('0'));
    }
    out
}

/// The four ranges of a field whose values on the shapes are `values`, the highest first, each as the text of its bottom (Value 1) and its top (Value 2).
pub(crate) fn offered(values: &[String]) -> Vec<(String, String)> {
    let (mut largest, mut smallest): (Option<Size>, Option<Size>) = (None, None);
    for value in values {
        let Some((negative, size)) = read(value) else { continue };
        let held = if negative { &mut smallest } else { &mut largest };
        if held.as_ref().is_none_or(|before| size > *before) {
            *held = Some(size);
        }
    }
    let end = |size: Option<&Size>| size.map_or(Some(0), end_of);
    let (top, bottom) = match (end(largest.as_ref()), end(smallest.as_ref())) {
        (Some(top), Some(below)) => (top, below.saturating_neg()),
        _ => (0, 0),
    };
    // A field that holds no number but 0 has the span 0 to 100.
    let (top, bottom) = if top == 0 && bottom == 0 { (WHOLE.saturating_mul(100), 0) } else { (top, bottom) };
    let quarter = top.saturating_sub(bottom) / 4;
    let at = |k: i128| bottom.saturating_add(quarter.saturating_mul(k));
    (0..4_i128).rev().map(|k| (text_of(at(k)), text_of(at(k + 1)))).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/graphic_ranges/tests.rs"]
mod tests;
