//! The data graphics of the drawing, and which shape of the page has which.

use super::GraphicTile;

/// The data graphics of the drawing, and which shape of the page has which.
#[derive(Default)]
pub(super) struct Listing {
    pub(super) graphics: Vec<GraphicTile>,
    /// Each shape of the page that has a data graphic of the drawing, and its name.
    pub(super) hosts: Vec<(u32, String)>,
}

impl Listing {
    /// How many shapes of the page have the data graphic `name`.
    pub(super) fn users_of(&self, name: &str) -> usize {
        self.hosts.iter().filter(|(_, held)| held.eq_ignore_ascii_case(name)).count()
    }
}
