//! The value of one character of the standard Base64 alphabet (RFC 4648 section 4): the one table every decoder of DiaCraft reads its characters by.

/// The six bits a character of the standard alphabet (`A-Z a-z 0-9 + /`) stands for, or `None` for any other byte: the padding `=`, a blank and a character of the URL-safe
/// alphabet are none. Each decoder keeps its own rules for those.
#[must_use]
pub const fn sextet(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/container/src/base64/tests.rs"]
mod tests;
