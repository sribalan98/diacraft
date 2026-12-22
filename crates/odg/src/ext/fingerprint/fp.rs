//! A fingerprint: 64 bits.

/// The number of hexadecimal digits of a fingerprint's text.
pub(crate) const DIGITS: usize = 16;

/// A fingerprint: 64 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Fp(pub(super) u64);

impl Fp {
    /// The 16 lowercase hexadecimal digits the file holds.
    pub(crate) fn text(self) -> String {
        format!("{:016x}", self.0)
    }

    /// The fingerprint a text holds: exactly [`DIGITS`] lowercase hexadecimal digits, and nothing else.
    pub(crate) fn parse(text: &str) -> Option<Fp> {
        if text.len() != DIGITS || !text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return None;
        }
        u64::from_str_radix(text, 16).ok().map(Fp)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/fingerprint/fp/tests.rs"]
mod tests;
