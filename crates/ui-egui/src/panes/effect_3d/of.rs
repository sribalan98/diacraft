//! Which of the two effects a control is for.

/// Which of the two effects a control is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Of {
    Bevel,
    Rotation,
}

impl Of {
    /// The window's command for the shapes selected.
    pub(super) const fn command(self) -> &'static str {
        match self {
            Of::Bevel => "format.bevel",
            Of::Rotation => "format.rotation3d",
        }
    }

    /// The engine's command, for a value typed for the shapes a field showed.
    pub(super) const fn engine(self) -> &'static str {
        match self {
            Of::Bevel => "shape.bevel",
            Of::Rotation => "shape.rotation_3d",
        }
    }

    pub(super) const fn reset_name(self) -> &'static str {
        match self {
            Of::Bevel => "pane.format.bevel.reset",
            Of::Rotation => "pane.format.rotation.reset",
        }
    }
}
