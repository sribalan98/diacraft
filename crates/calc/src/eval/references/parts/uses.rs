//! What a formula reads of the names that changed.

use std::ops::Range;

/// What a formula reads of the names that changed.
#[derive(Clone, Debug, Default)]
pub(super) struct Uses {
    /// A qualifier names a part whose lookup changed, or a dynamic evaluation may read such a name.
    pub(super) named: bool,
    /// It calls `MASTERNAME` or `NAME` of the sheet it is worked out on.
    pub(super) own_name: bool,
    /// Its static qualified calls in the walk's list, shared by every sheet that inherits the formula.
    pub(super) qualified: Range<usize>,
    /// A sheet-returning call chooses a target at run time.
    pub(super) dynamic_name: bool,
    /// It calls `USE` with a name of a master that finds another now.
    pub(super) uses_master: bool,
    /// It calls `THEME`, which reads the master a `USE` of its sheet names.
    pub(super) theme: bool,
}

impl Uses {
    pub(super) fn any(&self) -> bool {
        self.named || self.own_name || !self.qualified.is_empty() || self.dynamic_name || self.uses_master || self.theme
    }
}
