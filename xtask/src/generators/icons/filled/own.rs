//! What an element says of itself alone: whether it draws (`display`, `opacity`).

/// What an element says of itself alone: whether it draws (`display`, `opacity`). Each property is kept apart, so a `style` declaration overrides the
/// presentation attribute of the same property.
#[derive(Clone, Copy, Default)]
pub(super) struct Own {
    pub(super) hidden_by_display: bool,
    pub(super) hidden_by_opacity: bool,
}

impl Own {
    /// Whether the element is hidden by either of its own properties.
    pub(super) fn hidden(self) -> bool {
        self.hidden_by_display || self.hidden_by_opacity
    }
}
