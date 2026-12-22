//! What the pointer is over while rows are dragged, as the last frame found it.

/// What the pointer is over while rows are dragged, as the last frame found it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::panes::external_data) enum Over {
    /// Not over the drawing: letting go does nothing.
    Nothing,
    /// Over blank space of the page, at this point in inches: letting go makes shapes.
    Page((f64, f64)),
    /// Over this shape: letting go links the first row to it.
    Shape(u32),
}

impl Over {
    /// What the window state calls it.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Over::Nothing => "none",
            Over::Page(_) => "page",
            Over::Shape(_) => "shape",
        }
    }
}
