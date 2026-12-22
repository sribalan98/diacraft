//! A colour, red first.

/// A colour, red first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// `#rrggbb`, in lower case, as a file prints a colour a function made.
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// `#RRGGBB`, either case.
    pub fn from_hex(text: &str) -> Option<Rgb> {
        let digits = text.trim().strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |at: usize| digits.get(at..at + 2).and_then(|h| u8::from_str_radix(h, 16).ok());
        Some(Rgb { r: byte(0)?, g: byte(2)?, b: byte(4)? })
    }
}
