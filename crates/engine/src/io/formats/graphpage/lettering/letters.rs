//! How the text of a label is set.

use diacraft_color::Rgba;

/// How the text of a label is set.
#[derive(Clone, Debug)]
pub(crate) struct Letters {
    /// The family the file names. `None` leaves the drawing's own.
    pub(crate) family: Option<String>,
    /// The bits of the `Style` cell.
    pub(crate) style: u8,
    /// In points.
    pub(crate) size: f64,
    pub(crate) colour: Rgba,
}

impl Letters {
    /// What the text of a new shape is measured as.
    pub(crate) const USUAL: Letters = Letters { family: None, style: 0, size: 12.0, colour: Rgba::BLACK };
}
