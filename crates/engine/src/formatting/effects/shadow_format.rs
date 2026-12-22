//! What `shape.shadow` sets; a field left `None` is left alone (or, for a shadow that is being turned on, is the preset's).

use super::super::Rgb;
use super::super::theme_link::ThemeLink;

// ---- the shadow -----------------------------------------------------------------------------------------------------------------

/// What `shape.shadow` sets; a field left `None` is left alone (or, for a shadow that is being turned on, is the preset's).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShadowFormat {
    /// `Some(false)` takes the shadow away; anything else given turns it on.
    pub on: Option<bool>,
    pub colour: Option<Rgb>,
    /// Percent, 0 opaque to 100 clear.
    pub transparency: Option<f64>,
    /// Percent of the shape's size: 100 is the same size (`ShapeShdwScaleFactor` 1).
    pub size: Option<f64>,
    /// Points.
    pub blur: Option<f64>,
    /// Degrees clockwise from the right as seen on the page.
    pub angle: Option<f64>,
    /// Points.
    pub distance: Option<f64>,
    /// The cells that follow the theme: written as the call `THEMEVAL()`, with the numbers it reads, and the settings above are not written to them.
    pub theme: Option<ThemeLink>,
}

impl ShadowFormat {
    pub fn is_empty(&self) -> bool {
        *self == ShadowFormat::default()
    }
}
