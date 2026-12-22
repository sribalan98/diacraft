//! `MIN(Width*w, Height*h)`, the scale of a stencil that keeps its ratio and of the corners of a stencil's `roundrect`.

/// `MIN(Width*w, Height*h)`, the scale of a stencil that keeps its ratio and of the corners of a stencil's `roundrect`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Scale {
    pub(in crate::model) w: f64,
    pub(in crate::model) h: f64,
}

impl Scale {
    /// No scale: no coordinate counts in it.
    pub(in crate::model) const NONE: Scale = Scale { w: 0.0, h: 0.0 };
}
