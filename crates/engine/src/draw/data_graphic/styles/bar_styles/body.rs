//! The size of one value's drawing, its words apart, and where words said to be Interior stand in it (left, top, width, height): the whole of it where none.

/// The size of one value's drawing, its words apart, and where words said to be Interior stand in it (left, top, width, height): the whole of it where none.
pub(super) struct Body {
    pub(super) size: (f64, f64),
    pub(super) interior: Option<(f64, f64, f64, f64)>,
}

impl Body {
    /// A drawing whose words stand over it.
    pub(super) fn whole(width: f64, height: f64) -> Body {
        Body { size: (width, height), interior: None }
    }
}
