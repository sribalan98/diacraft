//! What `shape.reflection` writes; a field left `None` is left alone.

// ---- the fields ------------------------------------------------------------------------------------------------------------------

/// What `shape.reflection` writes; a field left `None` is left alone. Transparency and size are percent, blur and distance points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ReflectionFormat {
    pub transparency: Option<f64>,
    pub size: Option<f64>,
    pub blur: Option<f64>,
    pub distance: Option<f64>,
}

impl ReflectionFormat {
    /// "No Reflection".
    pub(super) const NONE: ReflectionFormat = ReflectionFormat { transparency: None, size: Some(0.0), blur: None, distance: None };

    pub(crate) fn is_empty(&self) -> bool {
        *self == ReflectionFormat::default()
    }

    /// `self` with every field `over` gives in place of its own.
    pub(crate) fn replaced_by(self, over: ReflectionFormat) -> ReflectionFormat {
        ReflectionFormat {
            transparency: over.transparency.or(self.transparency),
            size: over.size.or(self.size),
            blur: over.blur.or(self.blur),
            distance: over.distance.or(self.distance),
        }
    }
}
