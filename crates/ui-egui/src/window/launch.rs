//! How DiaCraft starts: on one new, untitled, empty, unsaved drawing with no File
//! view over it, or, with Show New screen on launch on, on the File view's Home page with that drawing behind it.
//!
//! The desktop app and the browser app start on it. A window made on a session with no drawing (`DiacraftApp::new`, which the window's tests and other hosts use) still has
//! none, and so do the command line and the MCP server.

use diacraft_engine::Session;
use serde_json::json;

use crate::DiacraftApp;
use crate::state::BackstagePage;

impl DiacraftApp {
    /// Whether Show New screen on launch is on: the person's setting, or this window's own for a window with no settings.
    pub(crate) fn new_screen_on_launch(&self) -> bool {
        self.prefs().map_or(self.ui.new_screen_on_launch, |profile| profile.get().interface.new_screen_on_launch)
    }

    /// Sets Show New screen on launch: kept with the person's settings, shortly after and when the window closes. It takes effect at the next start.
    pub(crate) fn set_new_screen_on_launch(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.new_screen_on_launch = on);
            }
            None => self.ui.new_screen_on_launch = on,
        }
    }

    /// What a program's start shows over its drawing (and -3): with Show New screen on launch on and no file named for the start, the File view on Home. **A program calls
    /// this last**, after the window has its settings and the start's file or requests, so that a start with a file never shows Home and the file, or its message, is seen.
    #[must_use]
    pub fn with_launch_page(mut self) -> DiacraftApp {
        if self.new_screen_on_launch() && !self.starts_with_a_file() {
            self.ui.backstage = Some(BackstagePage::Home);
        }
        self
    }
}

/// A session on the drawing a program starts with (and -2): `file.new` with no parameters, the command of Ctrl+N and of the Blank drawing tile, so that the paper, the
/// units, the View settings and the open stencils are the ones New gives, and a change of the blank drawing needs no second change for the start. If the command fails, the
/// failure is in the log, the session has no drawing and New works.
pub fn start_session() -> Session {
    let mut session = Session::new();
    if let Err(e) = session.execute("file.new", &json!({})) {
        log::warn!("could not start a new drawing: {e}");
    }
    session
}
