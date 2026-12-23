//! Things that went wrong with a link on the way, which a caller reports once.

/// Things that went wrong with a link on the way, which a caller reports once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Warnings(u8);

impl Warnings {
    /// A `Master` that names no master: the shape resolved as if it had none.
    pub const DANGLING_MASTER: Warnings = Warnings(1);
    /// A `MasterShape` that names no shape of the master, or a member with no instance above it.
    pub const DANGLING_MASTER_SHAPE: Warnings = Warnings(2);
    /// A style link to a style that does not exist.
    pub const DANGLING_STYLE: Warnings = Warnings(4);
    /// A style chain that comes back to a style it has been through.
    pub const STYLE_CYCLE: Warnings = Warnings(8);
    /// A style chain longer than [`MAX_STYLE_STEPS`](crate::sheet::resolve::MAX_STYLE_STEPS).
    pub const STYLE_CHAIN_TOO_LONG: Warnings = Warnings(16);

    /// Whether all of `other` is in this.
    pub fn contains(self, other: Warnings) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether there are none.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub(super) fn add(&mut self, other: Warnings) {
        self.0 |= other.0;
    }
}
