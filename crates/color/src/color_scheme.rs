//! A colour scheme: the twelve theme colours.

use serde::{Deserialize, Serialize};

use crate::{Rgba, SchemeSlot};

/// A colour scheme: the twelve theme colours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorScheme {
    pub name: String,
    pub colors: [Rgba; 12],
}

impl ColorScheme {
    pub fn get(&self, slot: SchemeSlot) -> Rgba {
        self.colors.get(index(slot)).copied().unwrap_or(Rgba::BLACK)
    }

    /// Sets the colour `slot` is answered with: one of the slots that are answered through another sets that other's.
    pub fn set(&mut self, slot: SchemeSlot, c: Rgba) {
        if let Some(v) = self.colors.get_mut(index(slot)) {
            *v = c;
        }
    }
}

/// Where in [`ColorScheme::colors`] the colour of `slot` is: the background and text slots and the placeholder are answered through the theme's
/// slots.
fn index(slot: SchemeSlot) -> usize {
    match slot {
        SchemeSlot::Dk1 | SchemeSlot::Tx1 => 0,
        SchemeSlot::Lt1 | SchemeSlot::Bg1 => 1,
        SchemeSlot::Dk2 | SchemeSlot::Tx2 => 2,
        SchemeSlot::Lt2 | SchemeSlot::Bg2 => 3,
        SchemeSlot::Accent1 | SchemeSlot::PhClr => 4,
        SchemeSlot::Accent2 => 5,
        SchemeSlot::Accent3 => 6,
        SchemeSlot::Accent4 => 7,
        SchemeSlot::Accent5 => 8,
        SchemeSlot::Accent6 => 9,
        SchemeSlot::Hlink => 10,
        SchemeSlot::FolHlink => 11,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/color/src/color_scheme/tests.rs"]
mod tests;
