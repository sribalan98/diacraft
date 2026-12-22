//! A colour as the cells of a file hold it: the formula and the lower-case hex value.

/// A colour as the cells of a file hold it: the formula and the lower-case hex value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// `#rrggbb` or `#RRGGBB`, and nothing else: the colour a person or a program names.
    pub fn parse(text: &str) -> Option<Rgb> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |i: usize| digits.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok());
        Some(Rgb(byte(0)?, byte(2)?, byte(4)?))
    }

    /// `RGB(60,120,216)`.
    pub fn formula(self) -> String {
        format!("RGB({},{},{})", self.0, self.1, self.2)
    }

    /// `#3c78d8`.
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/formatting/rgb/tests.rs"]
mod tests;
