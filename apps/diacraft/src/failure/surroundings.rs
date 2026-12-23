//! What a start can tell about the place it runs in, for [`Surroundings::shows_box`].

use crate::graphics::System;

use super::Cause;

/// Set to anything to never open the box: the failure is logged and written to standard error, and the exit code says it. For scripts and the tests of the app.
pub const NO_BOX_ENV: &str = "DIACRAFT_NO_ERROR_BOX";

/// What a start can tell about the place it runs in, for [`Surroundings::shows_box`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surroundings {
    pub system: System,
    /// Whether standard error is a terminal: somebody is reading it.
    pub stderr_is_terminal: bool,
    /// [`NO_BOX_ENV`] is set.
    pub opted_out: bool,
    /// `--control` was given: a script drives the app.
    pub scripted: bool,
    /// There is a screen to show a box on (always on Windows and macOS; on Linux a `DISPLAY` or a `WAYLAND_DISPLAY`).
    pub has_display: bool,
}

impl Surroundings {
    /// The surroundings of this process; `scripted` is whether `--control` was given.
    pub fn of_process(scripted: bool) -> Surroundings {
        use std::io::IsTerminal;
        let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
        let system = System::this();
        Surroundings {
            system,
            stderr_is_terminal: std::io::stderr().is_terminal(),
            opted_out: std::env::var_os(NO_BOX_ENV).is_some(),
            scripted,
            has_display: system != System::Other || set("DISPLAY") || set("WAYLAND_DISPLAY"),
        }
    }

    /// Whether `cause` is told in a message box here. A mistake in the command line or in a folder only on Windows, where nothing else would show it.
    pub fn shows_box(&self, cause: &Cause) -> bool {
        let command_line = matches!(cause, Cause::Arguments(_) | Cause::Folders(_));
        if command_line && self.system != System::Windows {
            return false;
        }
        !self.stderr_is_terminal && !self.opted_out && !self.scripted && self.has_display
    }
}
