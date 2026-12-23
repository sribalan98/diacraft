//! What the stamping of the group members' positions gave.

/// What the stamping of the group members' positions gave.
#[derive(Debug, Default)]
pub(in crate::write) struct Stamped {
    /// The file with the records, where they are not the ones it had.
    pub bytes: Option<Vec<u8>>,
    /// The memory left did not hold the read that measures the positions: the members this save changed have no record in the file, and the save says so.
    pub left_out: bool,
}
