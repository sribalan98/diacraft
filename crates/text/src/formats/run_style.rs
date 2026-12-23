//! One character format as the layout reads it.

use crate::formats::Sanitizer;
use crate::limits::{MAX_LENGTH, MAX_NAME_CHARS};
use crate::model::{CharFormat, Rgba, style};

/// The lines a character format asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Decor {
    pub underline: bool,
    pub double_underline: bool,
    pub overline: bool,
    pub strike: bool,
    pub double_strike: bool,
}

/// One character format as the layout reads it.
#[derive(Clone, Debug)]
pub(crate) struct RunStyle<'a> {
    pub font: &'a str,
    pub asian: &'a str,
    pub complex: &'a str,
    /// `Size`: 0 or less draws nothing.
    pub size: f64,
    /// The size complex script letters draw at.
    pub complex_size: f64,
    pub bold: bool,
    pub italic: bool,
    pub complex_bold: bool,
    pub complex_italic: bool,
    pub pos: u8,
    pub scale: f64,
    pub letterspace: f64,
    pub color: Rgba,
    pub opacity: f64,
    pub decor: Decor,
    /// `LangID`, as a culture name: what the shaper picks a script's local forms by. Empty for none.
    pub lang: &'a str,
}

impl<'a> RunStyle<'a> {
    pub fn new(c: &'a CharFormat, san: &mut Sanitizer) -> RunStyle<'a> {
        let size = san.len(c.size, 0.0).max(0.0);
        let complex_raw = san.share(c.complex_size, -1.0);
        let complex_size = if complex_raw > 0.0 {
            complex_raw.min(MAX_LENGTH)
        } else if complex_raw < 0.0 {
            size * -complex_raw
        } else {
            size
        };
        // FontScale 0 reads as 1, so a stored 0 doesn't lose the text; a negative one is read the same way.
        let scale = san.share(c.scale, 1.0);
        let scale = if scale > 0.0 { scale } else { 1.0 };
        let transparency = san.share(c.transparency, 0.0).clamp(0.0, 1.0);
        RunStyle {
            font: short(&c.font),
            asian: short(&c.asian_font),
            complex: short(&c.complex_font),
            size,
            complex_size: complex_size.min(MAX_LENGTH),
            bold: c.style & style::BOLD != 0,
            italic: c.style & style::ITALIC != 0,
            complex_bold: c.style & style::COMPLEX_BOLD != 0,
            complex_italic: c.style & style::COMPLEX_ITALIC != 0,
            pos: c.pos,
            scale,
            letterspace: san.len(c.letterspace, 0.0),
            color: c.color,
            opacity: 1.0 - transparency,
            decor: Decor {
                underline: c.style & style::UNDERLINE != 0,
                double_underline: c.double_underline,
                overline: c.overline,
                strike: c.strikethrough,
                double_strike: c.double_strikethrough,
            },
            lang: short(&c.lang),
        }
    }
}

/// A name cut at [`MAX_NAME_CHARS`] characters, without copying it.
pub(crate) fn short(name: &str) -> &str {
    name.char_indices().nth(MAX_NAME_CHARS).map_or(name, |(i, _)| name.get(..i).unwrap_or(name))
}
