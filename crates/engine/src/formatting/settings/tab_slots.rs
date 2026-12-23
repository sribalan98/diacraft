//! **The slot change** of the Text dialog's Tabs tab: the stops of the list the dialog opened with (`from`) and of the list at OK (`to`), each in order of place.

use super::{TabStop, same_stop};

/// **The slot change** of the Text dialog's Tabs tab: the stops of the list the dialog opened with (`from`) and of the list at OK (`to`),
/// each in order of place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabSlots {
    pub from: Vec<TabStop>,
    pub to: Vec<TabStop>,
}

impl TabSlots {
    /// Whether the list at OK is the list the dialog opened with: no slot changed.
    pub fn is_unchanged(&self) -> bool {
        self.from.len() == self.to.len() && self.from.iter().zip(&self.to).all(|(a, b)| same_stop(a, b))
    }
}
