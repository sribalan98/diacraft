//! What opening a profile found, for the person: every sentence of `notes` is something to say once, in the window's status bar or on the command line's standard error.

use std::path::PathBuf;

/// What opening a profile found, for the person: every sentence of `notes` is something to say once, in the window's status bar or on the command line's standard error.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The folder `config.toml` is in. `None` in the browser, in memory, and when isolated.
    pub dir: Option<PathBuf>,
    /// Which rule chose it, or why there is none (craft-settings' words).
    pub rule: String,
    /// Whether the settings are kept between runs: a folder or a host's storage, and not memory.
    pub persistent: bool,
    /// Why the profile will not save, when it will not.
    pub read_only: Option<String>,
    /// What was wrong, and what was done about it. Empty for a profile that opened as it should.
    pub notes: Vec<String>,
}

impl Report {
    /// The notes as one sentence, for a place that holds one (the status bar).
    pub fn sentence(&self) -> Option<String> {
        (!self.notes.is_empty()).then(|| self.notes.join("; "))
    }
}
