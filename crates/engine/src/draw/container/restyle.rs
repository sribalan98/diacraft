//! What a style or heading change needs of one container: where it is in the page's list, its `ID`, its size, the strip's thickness, the drawing units to a paper inch and its settings.

use super::design::Place;
use super::settings::Settings;
use crate::stencil::container::Side;

/// What a style or heading change needs of one container: where it is in the page's list, its `ID`, its size, the strip's thickness, the drawing units to a paper inch and its settings.
pub(super) struct Restyle {
    pub(super) at: usize,
    pub(super) id: u32,
    pub(super) size: (f64, f64),
    pub(super) band: f64,
    pub(super) scale: f64,
    pub(super) settings: Settings,
}

impl Restyle {
    pub(super) fn place(&self, page: u32, side: Side) -> Place {
        Place { page, at: self.at, id: self.id, size: self.size, side, scale: self.scale }
    }
}
