//! How much one master is used.

/// How much one master is used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Use {
    /// The shapes of pages and masters that are instances of it or name it by `USE`, in any cell. A shape counts once.
    pub shapes: usize,
    /// The styles that name it by `USE`.
    pub styles: usize,
    /// The pages whose own cells name it by `USE`: a page's custom colour set.
    pub pages: usize,
    /// The masters, other than itself, whose own cells name it by `USE`.
    pub masters: usize,
    /// The document's own sheet, when its cells name it by `USE`: 1 or 0.
    pub document: usize,
    /// The shapes that carry a data graphic it defines.
    pub graphics: usize,
    /// Whether a `USE` finds it by its universal name, which a new `NameU` would lose.
    pub by_universal_name: bool,
    /// Whether a `USE` finds it by its `Name` alone, which a new `Name` would lose.
    pub by_name: bool,
}

impl Use {
    /// Whether anything uses the master.
    pub(super) fn is_used(&self) -> bool {
        self.shapes > 0 || self.styles > 0 || self.pages > 0 || self.masters > 0 || self.document > 0 || self.graphics > 0
    }
}
