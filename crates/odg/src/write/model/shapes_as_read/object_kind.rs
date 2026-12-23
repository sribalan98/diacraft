//! Which element a callout, a dimension line or a 3-D scene of the model path was read from (the bullet on objects written again, item 1).

/// Which element a callout, a dimension line or a 3-D scene of the model path was read from (the bullet on objects written again, item 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObjectKind {
    /// A callout: `draw:caption`.
    Caption,
    /// A dimension line: `draw:measure`.
    Measure,
    /// A 3-D scene: `dr3d:scene`.
    Scene,
}

impl ObjectKind {
    /// The object an element of this local name is, when it is one of the three.
    pub(crate) fn of(element: &str) -> Option<ObjectKind> {
        match element {
            "caption" => Some(ObjectKind::Caption),
            "measure" => Some(ObjectKind::Measure),
            "scene" => Some(ObjectKind::Scene),
            _ => None,
        }
    }
}
