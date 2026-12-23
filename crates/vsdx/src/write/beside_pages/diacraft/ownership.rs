//! What a save finds of the relationships of a file's DiaCraft solution part.

use crate::write::trees::parts::RelRow;

/// What a save finds of the relationships of a file's DiaCraft solution part.
pub(super) struct Ownership {
    /// The part's relationship rows.
    pub(super) rows: Vec<RelRow>,
    /// The part is DiaCraft's ([`crate::carry::solution_is_ours`]).
    pub(super) ours: bool,
    /// Another relationships part of the file does not read, and may name a part of DiaCraft's.
    pub(super) others_unreadable: bool,
}
