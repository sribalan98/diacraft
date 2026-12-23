//! The paints of a list: the colours from the bottom one up, and colours drawn as another.

use super::Rgb;

/// The paints of a list: the colours from the bottom one up, and colours drawn as another.
#[derive(Clone, Debug, Default)]
pub struct Paints {
    pub colours: Vec<Rgb>,
    pub alike: Vec<(Rgb, Rgb)>,
}

impl Paints {
    /// The layer a colour is drawn in.
    pub(super) fn layer_of(&self, colour: Rgb) -> Option<usize> {
        let drawn = self.alike.iter().find(|(from, _)| *from == colour).map_or(colour, |(_, to)| *to);
        self.colours.iter().position(|c| *c == drawn)
    }
}
