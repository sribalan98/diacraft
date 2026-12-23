//! The `Type` of a shape.

use std::sync::Arc;

/// The `Type` of a shape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ShapeType {
    Shape,
    Group,
    Foreign,
    Guide,
    /// No `Type`: it occurs with `Del="1"` (68 files in the census), and MS-VSDX does not say what it means.
    #[default]
    Unspecified,
    /// A value no spec lists, kept as the text it was.
    Other(Arc<str>),
}

impl ShapeType {
    /// The `Type` attribute's value, if there is one.
    pub fn read(text: Option<&str>) -> ShapeType {
        match text {
            None => ShapeType::Unspecified,
            Some("Shape") => ShapeType::Shape,
            Some("Group") => ShapeType::Group,
            Some("Foreign") => ShapeType::Foreign,
            Some("Guide") => ShapeType::Guide,
            Some(other) => ShapeType::Other(Arc::from(other)),
        }
    }

    /// The text for the attribute, or `None` when there was none.
    pub fn text(&self) -> Option<&str> {
        match self {
            ShapeType::Shape => Some("Shape"),
            ShapeType::Group => Some("Group"),
            ShapeType::Foreign => Some("Foreign"),
            ShapeType::Guide => Some("Guide"),
            ShapeType::Unspecified => None,
            ShapeType::Other(text) => Some(text),
        }
    }
}
