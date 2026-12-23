//! The face a run is shown in: what the window's Font box and `shape.formatting` name for a run's text (`docs/commands/format.md`).
//!
//! The name is the one the renderer sets the run in, read by the function its own layout uses (`diacraft_render::FaceReader::named_font`), so the two
//! cannot read different cells, and it is **the document's or the theme's, as written**. Where no cell names a face it is the family of the
//! font database's default (`FontDb::default_family`), which depends on the faces the machine has. The database is the one the application shared
//! with the engine (`measure::set_measure_fonts`, `start_system_fonts`) **if it is in hand, and never waited for**: the window reads this in its
//! frame, and the scan of the machine's faces can take seconds. While the scan is going, or when nothing is shared (a library, a test, the control
//! channel without a window), the bundled faces answer. A caller that has the renderer's database asks [`look_of_in`](super::look_of_in) with it.

use std::cell::OnceCell;
use std::sync::{Arc, OnceLock};

use diacraft_doc::ShapeRef;
use diacraft_fonts::FontDb;

/// The face names of the runs of one document, as the window shows them.
pub(super) struct Faces<'r> {
    named: &'r dyn Fn(&ShapeRef, u32) -> Option<String>,
    fonts: &'r FontDb,
    /// The name of the default, asked of the database once for all the runs a call reads.
    default: OnceCell<Option<String>>,
}

impl<'r> Faces<'r> {
    /// `named` reads the face the cells of a run name; `fonts` is the database the renderer would draw an unnamed run in.
    pub(super) fn new(named: &'r dyn Fn(&ShapeRef, u32) -> Option<String>, fonts: &'r FontDb) -> Faces<'r> {
        Faces { named, fonts, default: OnceCell::new() }
    }

    /// The face the run `run` of the shape `at` is set in: the name its cells give, else the name of the default.
    pub(super) fn font_of(&self, at: &ShapeRef, run: u32) -> Option<String> {
        (self.named)(at, run).or_else(|| self.default.get_or_init(|| self.default_name()).clone())
    }

    fn default_name(&self) -> Option<String> {
        crate::tally::core::default_looked_up();
        self.fonts.default_family()
    }
}

/// The faces `shape.formatting` names a default from: the application's shared database when it is in hand, else the bundled faces, built once. A
/// view of the window that was read before the scan ended is read again when it has.
pub(super) fn query_fonts() -> Arc<FontDb> {
    static BUNDLED: OnceLock<Arc<FontDb>> = OnceLock::new();
    crate::measure::measure_fonts_now().unwrap_or_else(|| Arc::clone(BUNDLED.get_or_init(|| Arc::new(FontDb::bundled()))))
}
