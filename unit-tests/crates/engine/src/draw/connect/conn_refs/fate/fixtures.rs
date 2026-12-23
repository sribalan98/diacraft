use super::{Fate, Place};

impl Fate {
    /// A removed row whose successor is the row now at `index`, which has no name.
    pub fn removed_to(index: u32) -> Fate {
        Fate::Removed(Some(Place { index, name: None }))
    }
}
