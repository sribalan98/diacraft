//! What [`export_area`](crate::export_area) is asked.

use diacraft_color::Rgba;
use diacraft_render::export::TextMode;

use crate::limits::MAX_BYTES;

/// What [`export_area`](crate::export_area) is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct EmfOptions {
    /// The colour of the paper, drawn first; `None` leaves the area transparent.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    /// The most bytes of the file: past it the picture is refused ([`ExportError::TooLarge`](crate::ExportError::TooLarge)). At most
    /// [`limits::MAX_BYTES`](crate::limits::MAX_BYTES), which is the default.
    pub max_bytes: usize,
    /// EMF+ records beside the GDI records: the file is EMF+ Dual. On by default; off, the file is the GDI records alone, byte for
    /// byte as before.
    pub dual: bool,
}

impl Default for EmfOptions {
    fn default() -> EmfOptions {
        EmfOptions { paper: Some(Rgba::WHITE), text: TextMode::AsText, max_bytes: MAX_BYTES, dual: true }
    }
}
