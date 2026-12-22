//! The frame of a resize and who asks for it.

/// A shape's frame in its parent's frame: the corner at (`x`, `y`) and the size.
#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

/// Who asks for a resize: a person, whose size locks hold, or a layout, which reads a lock only for a formula.
#[derive(Clone, Copy)]
pub(super) enum Asker {
    Person,
    Layout,
}
