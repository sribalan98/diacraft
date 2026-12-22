//! Kani proof of `digits`: for **every** ASCII text of up to eleven bytes, the number of a text of digits that fits a `u32` and nothing else.

use super::digits;

/// The longest text the proof holds: eleven bytes, one past the ten digits of `u32::MAX`, so that a text that overflows is one of them.
const LONGEST: usize = 11;

/// `digits::<u32>` of any ASCII text of up to eleven bytes is the number its digits make, worked out with a `u64` (eleven digits fit it) and not with the standard
/// library's reading, when the text is not empty, every byte is a digit and the number fits a `u32`; and it is nothing otherwise.
#[kani::proof]
#[kani::unwind(13)]
fn a_text_is_a_u32_exactly_when_it_is_digits_that_fit() {
    let raw: [u8; LONGEST] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= LONGEST);
    kani::assume(raw.iter().all(u8::is_ascii));
    let Some(bytes) = raw.get(..len) else { return };
    let text = std::str::from_utf8(bytes).unwrap_or("x");
    let mut all_digits = len > 0;
    let mut value = 0u64;
    for &b in bytes {
        all_digits &= b.is_ascii_digit();
        value = value.saturating_mul(10).saturating_add(u64::from(b.wrapping_sub(b'0')));
    }
    let want = if all_digits { u32::try_from(value).ok() } else { None };
    let got = digits::<u32>(text);
    assert!(got == want);
    kani::cover!(got.is_some() && len == 10, "ten digits that fit");
    kani::cover!(all_digits && got.is_none(), "digits that do not fit");
    kani::cover!(len == 0, "the empty text");
    kani::cover!(!all_digits && len > 0, "a text with a byte that is no digit");
}
