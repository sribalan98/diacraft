//! What a section allows.

use super::SheetKind;

/// What a section allows. The design gives one column for the rows added and deleted and one for the section inserted and deleted,
/// so [`SectionRules::insertable`] and [`SectionRules::deletable`] are equal in every section; they are two fields so that a section can
/// allow one and not the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SectionRules {
    /// Rows can be added to the section, and deleted from it. `false` where the text makes the rows, or the section is one row of cells.
    pub rows_addable: bool,
    /// The section can be inserted, on the kinds of sheet in `kinds`.
    pub insertable: bool,
    /// The section can be deleted, on the kinds of sheet in `kinds`. `false` for Shape Transform: a shape always has one.
    pub deletable: bool,
    /// The kinds of sheet the section can be inserted on and deleted from; empty where it cannot be.
    pub kinds: &'static [SheetKind],
    /// Rows past this many are ignored by whatever reads the section (the index says so of the two gradients' tenth stop). A row can still be
    /// added past it, and the answer says so.
    pub row_limit: Option<u32>,
}

impl SectionRules {
    /// Whether the section can be inserted on a sheet of `kind`.
    pub fn can_insert_on(&self, kind: SheetKind) -> bool {
        self.insertable && self.kinds.contains(&kind)
    }

    /// Whether the section can be deleted from a sheet of `kind`.
    pub fn can_delete_on(&self, kind: SheetKind) -> bool {
        self.deletable && self.kinds.contains(&kind)
    }
}
