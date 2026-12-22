//! A Protection lock (section `Protection`) that one of the routes here reads.

/// A Protection lock (section `Protection`) that one of the routes here reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// `LockWidth`: the width is kept in sizing, and a line keeps its length and its direction.
    Width,
    /// `LockHeight`: the height is kept in sizing.
    Height,
    /// `LockAspect`: sized in proportion only.
    Aspect,
    /// `LockRotate`: not turned, and not flipped (flips count too, the project rule reversed).
    Rotate,
    /// `LockBegin`: a line's begin point stays put.
    Begin,
    /// `LockEnd`: a line's end point stays put.
    End,
    /// `LockDelete`: not deleted.
    Delete,
    /// `LockSelect`: not selected, while Protect Document's shapes are on.
    Select,
    /// `LockFormat`: not formatted.
    Format,
    /// `LockCustProp`: Define Shape Data is off for it.
    CustProp,
    /// `LockGroup`: not ungrouped, and its members are not deleted, taken out or added to.
    Group,
    /// `LockFromGroupFormat`: a format given to its group does not reach it.
    FromGroupFormat,
}

impl Lock {
    /// The cell that holds the lock.
    pub const fn cell(self) -> &'static str {
        match self {
            Lock::Width => "LockWidth",
            Lock::Height => "LockHeight",
            Lock::Aspect => "LockAspect",
            Lock::Rotate => "LockRotate",
            Lock::Begin => "LockBegin",
            Lock::End => "LockEnd",
            Lock::Delete => "LockDelete",
            Lock::Select => "LockSelect",
            Lock::Format => "LockFormat",
            Lock::CustProp => "LockCustProp",
            Lock::Group => "LockGroup",
            Lock::FromGroupFormat => "LockFromGroupFormat",
        }
    }

    /// What the lock is against, in the words "locked against ...".
    pub(super) const fn against(self) -> &'static str {
        match self {
            Lock::Width => "changes to its width",
            Lock::Height => "changes to its height",
            Lock::Aspect => "sizing out of proportion",
            Lock::Rotate => "turning and flipping",
            Lock::Begin => "moving its begin point",
            Lock::End => "moving its end point",
            Lock::Delete => "deletion",
            Lock::Select => "selection",
            Lock::Format => "formatting",
            Lock::CustProp => "changes to its Shape Data fields",
            Lock::Group => "changes to its members",
            Lock::FromGroupFormat => "formatting from its group",
        }
    }
}
