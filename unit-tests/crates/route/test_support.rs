//! What the router's tests read that the program does not: how many legs were left out.

use crate::Wires;

impl Wires {
    /// How many legs were left out for being neither level nor upright, not finite or beyond the limit, or of no length.
    pub fn skipped_legs(&self) -> usize {
        self.skipped
    }
}
