//! The colour of text: a colour, a colour of the page's theme (which follows the theme), or the theme's own colour for text (Use Default).

use super::super::Rgb;
use super::super::shape_cells::{Paint, parse_paint};
use crate::draw::Problem;
use crate::theme::ThemePick;

/// The colour of text: a colour, a colour of the page's theme (which follows the theme), or the theme's own colour for text (Use Default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextPaint {
    Colour(Rgb),
    Theme(ThemePick),
    Default,
}

impl TextPaint {
    /// The paint a command's `color` names: `#RRGGBB`, `theme:accent2` (with a tint, `theme:accent2:40`) or `default`; there is no `none` for text.
    pub fn parse(text: &str) -> Result<TextPaint, Problem> {
        match parse_paint(text, "color", false)? {
            Paint::Colour(rgb) => Ok(TextPaint::Colour(rgb)),
            Paint::Theme(pick) => Ok(TextPaint::Theme(pick)),
            Paint::Default => Ok(TextPaint::Default),
            Paint::None => Err(Problem::bad("`color` takes no `none`: a text has a colour")),
        }
    }

    pub(super) fn is_themed(self) -> bool {
        !matches!(self, TextPaint::Colour(_))
    }
}
