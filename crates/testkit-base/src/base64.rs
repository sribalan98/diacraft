//! Standard Base64 encoding for tests: one line, or broken into lines with a separator.

/// `bytes` as standard Base64: the alphabet `A-Z a-z 0-9 + /`, padded with `=`, in one line.
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let n = group.iter().fold(0u32, |acc, b| acc << 8 | u32::from(*b)) << (8 * (3 - group.len()));
        for k in 0..4 {
            if k <= group.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * k) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The Base64 of `bytes`, broken into lines of `width` characters with `separator` between them.
pub fn base64_lines(bytes: &[u8], width: usize, separator: &str) -> String {
    let text = base64(bytes);
    if width == 0 || text.len() <= width {
        return text;
    }
    let mut out = String::with_capacity(text.len() + separator.len() * (text.len().div_ceil(width) - 1));
    for (at, line) in text.as_bytes().chunks(width).enumerate() {
        if at > 0 {
            out.push_str(separator);
        }
        out.extend(line.iter().map(|&byte| char::from(byte)));
    }
    out
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/testkit-base/src/base64/tests.rs"]
mod tests;
