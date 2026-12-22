//! What the settings of an item ask of its fill and line.

use super::{BORDER, FILL};
use crate::draw::data_graphic::definition::Item;
use crate::draw::data_graphic::settings;

/// What the settings of an item ask of its fill and line.
#[derive(Clone, Copy)]
pub(super) struct Paint {
    pub(super) filled: bool,
    pub(super) outlined: bool,
    pub(super) underlined: bool,
}

impl Paint {
    pub(super) fn of(item: &Item) -> Paint {
        Paint {
            filled: settings::is(item, FILL.caption, "Filled"),
            outlined: settings::is(item, BORDER.caption, "Outline"),
            underlined: settings::is(item, BORDER.caption, "Bottom"),
        }
    }
}
