//! What `shape.soft_edges` writes: a size in points.

/// What `shape.soft_edges` writes: a size in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct SoftEdgesFormat {
    pub size: Option<f64>,
}

impl SoftEdgesFormat {
    /// "No Soft Edges".
    pub(super) const NONE: SoftEdgesFormat = SoftEdgesFormat { size: Some(0.0) };

    pub(crate) fn is_empty(&self) -> bool {
        *self == SoftEdgesFormat::default()
    }

    pub(crate) fn replaced_by(self, over: SoftEdgesFormat) -> SoftEdgesFormat {
        SoftEdgesFormat { size: over.size.or(self.size) }
    }
}
