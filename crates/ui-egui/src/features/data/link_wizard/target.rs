//! What a pair compares its data column with: the shape's text, its name, or its Shape Data field of a label.

use diacraft_engine::shown;

use super::NAME_CHARS;

/// What a pair compares its data column with: the shape's text, its name, or its Shape Data field of a label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Text,
    Name,
    Field(String),
}

impl Target {
    /// What the Shape Field list says of it.
    pub(super) fn caption(&self) -> String {
        match self {
            Target::Text => "Shape text".to_owned(),
            Target::Name => "Shape name".to_owned(),
            Target::Field(label) => shown(label, NAME_CHARS),
        }
    }
}
