//! The flags of a section written from runs: `NoShow` is always 0, a hidden section being read by no operation.

/// The flags of a section written from runs: `NoShow` is always 0, a hidden section being read by no operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw::shapeops) struct Flags {
    pub no_fill: bool,
    pub no_line: bool,
    pub no_snap: bool,
    pub no_quick_drag: bool,
}

impl Flags {
    /// The flags of a section that is new, with `NoFill` as given: the other three are 0.
    pub(in crate::draw::shapeops) const fn new(no_fill: bool) -> Flags {
        Flags { no_fill, no_line: false, no_snap: false, no_quick_drag: false }
    }
}
