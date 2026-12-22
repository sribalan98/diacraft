//! How the text of a label is set.

use diacraft_color::Rgba;

/// How the text of a label is set.
#[derive(Clone, Debug, PartialEq)]
pub struct Letters {
    /// The family the file names, but for those that only stand for a usual one.
    pub family: Option<String>,
    /// In the file's units, which are points.
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub colour: Rgba,
}

impl Letters {
    /// The letters of a label that says nothing of them.
    pub const USUAL: Letters = Letters { family: None, size: 12.0, bold: false, italic: false, underline: false, colour: Rgba::BLACK };
}
