//! The faces a print is laid out in.

use diacraft_fonts::FontDb;
use diacraft_render::Renderer;

/// The faces a print is laid out in.
#[derive(Clone)]
pub(crate) enum PrintFonts {
    /// The faces the application found once and shares with its pictures, its previews and its commits (`DiacraftApp::with_fonts`).
    Shared(diacraft_engine::measure::SharedFonts),
    /// The machine's faces and the bundled ones, read for the job on its thread: a window that was given no shared database.
    System,
}

impl PrintFonts {
    /// The renderer of a print job. Where the machine's faces are read, or waited for, it is the job's thread that does it.
    pub(crate) fn renderer(self) -> Renderer {
        match self {
            PrintFonts::Shared(fonts) => Renderer::with_shared_fonts(fonts.get()),
            PrintFonts::System => Renderer::with_fonts(FontDb::system_and_bundled()),
        }
    }
}
