//! Which of the two dialogs it is.

/// Which of the two dialogs it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Find,
    Replace,
}

impl Mode {
    /// The word `window.find` takes and the window state gives.
    pub const fn name(self) -> &'static str {
        match self {
            Mode::Find => "find",
            Mode::Replace => "replace",
        }
    }

    /// The mode a word names.
    pub fn from_name(name: &str) -> Option<Mode> {
        [Mode::Find, Mode::Replace].into_iter().find(|m| m.name().eq_ignore_ascii_case(name))
    }

    pub(super) const fn title(self) -> &'static str {
        match self {
            Mode::Find => "Find",
            Mode::Replace => "Replace",
        }
    }
}
