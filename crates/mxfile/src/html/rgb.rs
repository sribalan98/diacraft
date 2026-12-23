//! A colour a label gives a run: red, green and blue, 0 to 255 each (what is transparent in a colour is not read).

/// A colour a label gives a run: red, green and blue, 0 to 255 each (what is transparent in a colour is not read).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

impl Rgb {
    /// The colour with these three parts.
    pub fn new(r: u8, g: u8, b: u8) -> Rgb {
        Rgb { r, g, b }
    }
}
