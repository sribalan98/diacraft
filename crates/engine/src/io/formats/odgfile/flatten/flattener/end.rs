//! What becomes of the formulas of an end of a 1-D shape in the copy an `.odg` save writes.

/// What becomes of the formulas of an end of a 1-D shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    /// The reader gives them back from the file's own glue.
    Glued,
    /// DiaCraft's data carries them: nothing of the file glues the end, which may be held by a guide, or the end is glued by a formula that is not the glue's own.
    Own,
    /// The end is a member's whose place the reader works out from the box of the members: it is its value.
    Lost,
}
