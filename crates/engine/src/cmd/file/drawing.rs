//! How a page is drawn as a picture: the type, and the choices `file.export` takes for it.

use diacraft_render::export::TextMode;

use super::picture::Picture;

/// How a page is drawn as a picture: the type, and the choices `file.export` takes for it.
pub(super) struct Drawing {
    pub(super) format: Picture,
    pub(super) dpi: Option<f64>,
    pub(super) text: TextMode,
    pub(super) transparent: bool,
}

impl Drawing {
    /// A page as a save draws it, which has no choices of its own: 96 pixels to the inch, letters as text, on white paper.
    pub(super) fn plain(format: Picture) -> Drawing {
        Drawing { format, dpi: None, text: TextMode::AsText, transparent: false }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/drawing/tests.rs"]
mod tests;
