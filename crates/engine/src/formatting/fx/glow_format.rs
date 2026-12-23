//! What `shape.glow` writes: a size in points, a colour, a transparency in percent.

use super::super::Rgb;

/// What `shape.glow` writes: a size in points, a colour, a transparency in percent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GlowFormat {
    pub colour: Option<Rgb>,
    pub size: Option<f64>,
    pub transparency: Option<f64>,
}

impl GlowFormat {
    /// "No Glow": the size alone (the colour stays).
    pub(super) const NONE: GlowFormat = GlowFormat { colour: None, size: Some(0.0), transparency: None };

    pub(crate) fn is_empty(&self) -> bool {
        *self == GlowFormat::default()
    }

    pub(crate) fn replaced_by(self, over: GlowFormat) -> GlowFormat {
        GlowFormat { colour: over.colour.or(self.colour), size: over.size.or(self.size), transparency: over.transparency.or(self.transparency) }
    }
}
