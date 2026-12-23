//! One swatch of the palette: what it is called, the colour it comes to on this page, and what picking it writes.

use super::{ThemePick, colour_name};
use crate::formatting::Rgb;

/// One swatch of the palette: what it is called, the colour it comes to on this page, and what picking it writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swatch {
    pub pick: ThemePick,
    /// The colour the formula works out to, or `None` where the page's theme cannot answer (a drawing's own theme part that lacks it).
    pub colour: Option<Rgb>,
}

impl Swatch {
    /// The tooltip: the name of the colour, the theme's name for it and its shade: `Turquoise, Accent 6, Darker 25%`.
    pub fn tooltip(&self) -> String {
        match self.colour {
            Some(colour) => format!("{}, {}", colour_name(colour), self.pick.label()),
            None => self.pick.label(),
        }
    }
}
