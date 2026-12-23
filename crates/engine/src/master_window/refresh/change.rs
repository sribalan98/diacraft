//! What an update does to one instance.

use diacraft_doc::ShapeType;

use super::{Departing, Located};

/// What an update does to one instance.
pub(in crate::master_window) struct Change {
    pub(super) at: Located,
    pub(super) kind: Option<ShapeType>,
    /// The `ID` the first new member of the instance is given, when its members change. The members are made again from those the instance holds when the change is written, so that what
    /// the update wrote to a member that stays (the glue of a connector that came off, a hold that was released) is kept.
    pub(super) first_id: Option<u32>,
    /// The members the change takes away, and the ones inside them that stay.
    pub(super) leaving: Departing,
}

impl Change {
    /// The page of the instance.
    pub(in crate::master_window) fn page(&self) -> u32 {
        self.at.page
    }

    /// The places, from the top of the page, of the outermost members the change takes away.
    pub(in crate::master_window) fn takes_away(&self) -> impl Iterator<Item = Vec<u32>> + '_ {
        self.leaving.paths.iter().map(|below| self.at.path.iter().chain(below).copied().collect())
    }

    /// The `ID`s of the members inside the ones the change takes away that stay.
    pub(in crate::master_window) fn stays(&self) -> &[u32] {
        &self.leaving.stays
    }
}
