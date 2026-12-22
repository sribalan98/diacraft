//! A whole number written as digits and nothing else.

use std::str::FromStr;

/// The number `text` is when it is ASCII digits and nothing else: no sign, no blank, no separator, and not empty. `None` for any other text, and for digits that do not fit `T`.
///
/// Leading zeros are digits, so `00000000001` is 1 whatever its length: a caller that wants a longest text checks `text.len()` first.
#[must_use]
pub fn digits<T: FromStr>(text: &str) -> Option<T> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/digits/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/doc/src/digits/kani_proofs.rs"]
mod kani_proofs;
