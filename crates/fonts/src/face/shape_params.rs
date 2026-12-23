//! How to shape one stretch of text.

use crate::script::ScriptTag;

/// How to shape one stretch of text.
#[derive(Clone, Copy, Debug)]
pub struct ShapeParams<'a> {
    /// Right to left: an odd bidi level. The glyphs come back in visual order.
    pub rtl: bool,
    /// The script, or `None` to let the shaper guess it from the text.
    pub script: Option<ScriptTag>,
    /// A BCP 47 language, or `None` for the script's default.
    pub language: Option<&'a str>,
    /// Draw at nominal advances: no kerning and no optional ligatures. A line's width is then the sum of its characters'
    /// advances, which is what measured. A shaper's required forms, a mark's place and a
    /// script's joining stay on.
    pub nominal: bool,
}

impl Default for ShapeParams<'_> {
    fn default() -> Self {
        ShapeParams { rtl: false, script: None, language: None, nominal: true }
    }
}
