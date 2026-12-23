//! What the window's tests ask that needs nothing private to a window file: the licences window and the list it shows, the proofing
//! dictionaries read in the frame, and the build the splash names.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::OnceLock;

use diacraft_engine::build_info::BuildInfo;

use crate::app::DiacraftApp;
#[cfg(not(target_arch = "wasm32"))]
use crate::window::licenses::{COLUMNS, TEXT, wrap_rows};

impl DiacraftApp {
    /// Whether the Third-party licences window is open.
    pub fn licenses_open(&self) -> bool {
        self.ui.licenses.is_some()
    }

    /// Reads the dictionaries of the open text editor in the frame that needs them, for a test that must not depend on when a thread finishes.
    #[must_use]
    pub fn with_inline_dictionaries(mut self) -> DiacraftApp {
        self.ui.proof.inline_dictionaries = true;
        self
    }

    /// Whether the Custom Dictionaries window is open. For tests and agents.
    pub fn custom_dictionaries_open(&self) -> bool {
        self.ui.proof.dictionaries.is_some()
    }

    /// Gives the window the build it says in the splash and About panel in place of the engine's (`diacraft_engine::build_info`): for a test, which then does not depend on the
    /// commit it was built at.
    pub fn with_build_info(mut self, build: BuildInfo) -> DiacraftApp {
        self.build = build;
        self
    }
}

/// The rows of [`TEXT`], made once.
#[cfg(not(target_arch = "wasm32"))]
pub fn rows() -> &'static [String] {
    static ROWS: OnceLock<Vec<String>> = OnceLock::new();
    ROWS.get_or_init(|| wrap_rows(TEXT, COLUMNS))
}
