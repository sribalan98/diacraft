//! The colours of a cell, resolved (S-R17): `None` is no colour (no fill, no line, no text colour).

use super::{Colour, Key};

/// The colours of a cell, resolved (S-R17): `None` is no colour (no fill, no line, no text colour).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Paints {
    /// `fillColor`.
    pub fill: Option<Colour>,
    /// `strokeColor`.
    pub stroke: Option<Colour>,
    /// `fontColor`.
    pub font: Option<Colour>,
    /// `gradientColor`.
    pub gradient: Option<Colour>,
    /// `labelBackgroundColor`.
    pub label_background: Option<Colour>,
    /// `swimlaneFillColor`.
    pub swimlane_fill: Option<Colour>,
    /// `labelBorderColor`.
    pub label_border: Option<Colour>,
}

impl Paints {
    /// The colour of `key`, a key that holds a colour: `None` for no colour, and for any other key.
    pub fn of(&self, key: Key) -> Option<Colour> {
        match key {
            Key::FillColor => self.fill,
            Key::StrokeColor => self.stroke,
            Key::FontColor => self.font,
            Key::GradientColor => self.gradient,
            Key::LabelBackgroundColor => self.label_background,
            Key::SwimlaneFillColor => self.swimlane_fill,
            Key::LabelBorderColor => self.label_border,
            _ => None,
        }
    }
}
