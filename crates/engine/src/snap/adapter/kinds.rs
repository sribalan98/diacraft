//! Which of the targets that are places a snap looks for.

/// Which of the targets that are places a snap looks for.
#[derive(Clone, Copy, Default)]
pub(super) struct Kinds {
    pub(super) connection_points: bool,
    pub(super) handles: bool,
    pub(super) vertices: bool,
    pub(super) outline: bool,
    pub(super) crossings: bool,
}

impl Kinds {
    pub(super) fn any(&self) -> bool {
        self.connection_points || self.handles || self.outlines()
    }

    /// Whether the outlines of the shapes near are read.
    pub(super) fn outlines(&self) -> bool {
        self.vertices || self.outline || self.crossings
    }
}
