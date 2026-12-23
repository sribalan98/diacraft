//! Which effects worked from the silhouette a shape asks for.

/// Which effects worked from the silhouette a shape asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Wanted {
    pub glow: bool,
    pub soft: bool,
    pub reflection: bool,
    pub inner: bool,
}

impl Wanted {
    pub(crate) fn any(self) -> bool {
        self.glow || self.soft || self.reflection || self.inner
    }
}
