//! The parts of one page the rules read.

use super::{Bed, Plant};

/// The parts of one page the rules read.
#[derive(Debug, Default)]
pub(in crate::solutions::garden) struct PageParts {
    /// In the page's order.
    pub plants: Vec<Plant>,
    pub beds: Vec<Bed>,
    /// The language of the page's Planting Key (an index of the calendars' seven), English when it has none.
    pub language: usize,
    /// Whether the page has more top-level shapes than the rules read.
    pub cut: bool,
}

impl PageParts {
    pub(in crate::solutions::garden) fn plant(&self, id: u32) -> Option<&Plant> {
        self.plants.iter().find(|p| p.id == id)
    }
}
