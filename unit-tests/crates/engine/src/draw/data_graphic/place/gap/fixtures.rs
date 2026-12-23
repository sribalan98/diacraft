//! The gaps the unit tests and the Kani harnesses of `gap` place items with.

use super::Gap;

impl Gap {
    /// No room, as the page of a drawing at one to one reads it where the row says 0.
    pub(in crate::draw::data_graphic) const NONE: Gap = Gap { length: 0.0, per_inch: 1.0 };
}
