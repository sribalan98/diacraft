//! How the real cells are chosen.

/// How the real cells are chosen: the first agreed cell of each kind of value in a file (a number, a date, a Boolean, a text, a colour, a currency, a
/// point, a constructor and an error), so that every comparison has a cell, and one more in a thousand of the others, by the cell's place in the walk.
/// A file with a cell that agreed has at least one salted cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaltPolicy {
    /// The seed of the choice: fixed, so a second run salts the same cells.
    pub seed: u64,
    /// One cell in this many is salted besides the first of each kind (at least 1).
    pub one_in: u64,
}

impl SaltPolicy {
    /// The salt of every scored run: one cell in a thousand, from a fixed seed.
    pub const STANDARD: SaltPolicy = SaltPolicy { seed: 0x5A17_0DD5_EED5_A17E, one_in: 1_000 };

    /// Whether the candidate numbered `index` (counting every candidate of the file from 0) is one of the sample.
    pub(super) fn picks(&self, index: u64) -> bool {
        diacraft_doc::splitmix64(self.seed ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15)).is_multiple_of(self.one_in.max(1))
    }
}
