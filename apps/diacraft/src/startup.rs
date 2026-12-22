//! The window's start: the font scan on a thread of its own at the top of `main`, then the first drawing in the creator.
//!
//! **The first frame never waits for the faces.** Reading the machine's font folders takes about 6 ms warm and seconds on a cold disk (the scan
//! stops at eight), and the window must open at once. [`begin`] starts the scan on a thread of its own before `eframe` is started; [`start`], in
//! `eframe`'s creator, opens the session and the first drawing without waiting for it. What waits is whatever needs the faces: a commit that
//! measures text, the first time (the engine asks for them then, `diacraft_engine::measure`), and the page's picture, the Print view's sheets,
//! a print and the Font box, each on a thread of its own (`DiacraftApp::with_fonts`). So nothing measures in the bundled faces once the window
//! can show the machine's. A scan that panics falls back to the bundled faces, with a warning in the log.

use diacraft_engine::Session;
use diacraft_engine::measure::{self, SharedFonts};
use diacraft_fonts::FontDb;

/// What the window starts with.
pub struct Started {
    /// A session on an empty new drawing: the window opens on one and not on a screen with nothing in it.
    pub session: Session,
    /// The faces, which may still be being read: shared with the engine's commits and given to the window.
    pub fonts: SharedFonts,
}

/// Starts reading the machine's faces and the bundled ones on a thread of its own and shares them with the engine; returns at once. The first
/// thing in `main`, before `eframe` is started.
pub fn begin() -> SharedFonts {
    begin_with(FontDb::system_and_bundled)
}

/// As [`begin`], with `scan` for the work on the thread: the seam the tests hold a scan back or make it fail with.
pub fn begin_with(scan: impl FnOnce() -> FontDb + Send + 'static) -> SharedFonts {
    measure::scan_fonts_with(scan)
}

/// `eframe`'s creator, up to the window: the session with its first drawing, the one the browser app starts on too (`diacraft_ui_egui::start_session`, and -2). It does not
/// wait for the faces: a new drawing measures no text.
pub fn start(fonts: SharedFonts) -> Started {
    Started { session: diacraft_ui_egui::start_session(), fonts }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/startup/tests.rs"]
mod tests;
