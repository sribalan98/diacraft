//! What the person asked of the dialog in a frame.

/// What the person asked of the dialog in a frame.
#[derive(Clone, Copy, Default)]
pub(super) struct Asked {
    pub(super) ok: bool,
    pub(super) cancel: bool,
}

impl Asked {
    pub(super) fn or(self, other: Asked) -> Asked {
        Asked { ok: self.ok || other.ok, cancel: self.cancel || other.cancel }
    }
}
