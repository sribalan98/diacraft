//! Where the drawers of the page pictures come from: one source for the window, which makes a drawer whenever a view needs one.
//!
//! The first view and every view opened later draw in the same faces: the machine's, the set the application found once and shares with the engine, or the
//! bundled ones. The source also says whether a picture is drawn on a thread of its own or on the calling thread. A test's source hands its drawer to the
//! first request and the bundled faces to the others, so a window that was given one drawer can still open a second view.

use std::sync::Mutex;

use diacraft_engine::measure::SharedFonts;

use crate::canvas::render_worker::{MakeDrawer, bundled_drawer, shared_drawer, system_drawer};

/// What a source makes its drawers from.
enum Drawers {
    /// The machine's faces and the bundled ones, read by the worker's thread for this drawer alone.
    System,
    /// The faces the application found once and shares with the engine.
    Shared(SharedFonts),
    /// One drawer, handed to the first request; the bundled faces serve every request after it.
    Given(Mutex<Option<MakeDrawer>>),
    /// A maker that is called once for each request.
    Custom(Box<dyn Fn() -> MakeDrawer + Send + Sync>),
}

/// How the pictures of a window are drawn: the drawers' faces, and the thread they run on.
pub(crate) struct PictureSource {
    drawers: Drawers,
    inline: bool,
}

impl PictureSource {
    /// Pictures drawn on worker threads in the machine's faces.
    pub(crate) fn system() -> PictureSource {
        PictureSource { drawers: Drawers::System, inline: false }
    }

    /// Pictures drawn on worker threads in the shared faces.
    pub(crate) fn shared(fonts: SharedFonts) -> PictureSource {
        PictureSource { drawers: Drawers::Shared(fonts), inline: false }
    }

    /// Pictures drawn with `make` for the first request and in the bundled faces after it, on a worker thread or, with `inline`, on the calling thread.
    pub(crate) fn given(make: MakeDrawer, inline: bool) -> PictureSource {
        PictureSource { drawers: Drawers::Given(Mutex::new(Some(make))), inline }
    }

    /// Pictures drawn with a drawer from `make`, which is called once for each request.
    pub(crate) fn custom(make: impl Fn() -> MakeDrawer + Send + Sync + 'static, inline: bool) -> PictureSource {
        PictureSource { drawers: Drawers::Custom(Box::new(make)), inline }
    }

    /// A drawer for a worker that is about to start.
    pub(crate) fn make(&self) -> MakeDrawer {
        match &self.drawers {
            Drawers::System => system_drawer(),
            Drawers::Shared(fonts) => shared_drawer(fonts.clone()),
            Drawers::Given(slot) => slot.lock().ok().and_then(|mut given| given.take()).unwrap_or_else(bundled_drawer),
            Drawers::Custom(make) => make(),
        }
    }

    /// Whether pictures are drawn on the calling thread.
    pub(crate) fn is_inline(&self) -> bool {
        self.inline
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/picture/source/tests.rs"]
mod tests;
