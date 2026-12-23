//! A shape of the page, as the pane needs it.

use super::ShapeField;

/// A shape of the page, as the pane needs it.
pub(super) struct Held {
    pub(super) id: u32,
    /// Its fields, each name once.
    pub(super) fields: Vec<ShapeField>,
    /// The name, in lower case, of the data graphic it names, when the drawing has one by that name.
    pub(super) graphic: Option<String>,
    /// It is on a locked layer, so a change that names no shapes passes over it.
    pub(super) locked: bool,
    /// It can have a data graphic: it is no guide and no picture.
    pub(super) takes: bool,
}

impl Held {
    /// Its field that is compared as `key`.
    pub(super) fn field(&self, key: &str) -> Option<&ShapeField> {
        self.fields.iter().find(|f| f.key == key)
    }
}
