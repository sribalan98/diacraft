//! The value of one hexadecimal digit.

/// The value of the hexadecimal digit `b`, in either case, and `None` for any other byte.
pub const fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/color/src/hex_digit/tests.rs"]
mod tests;
