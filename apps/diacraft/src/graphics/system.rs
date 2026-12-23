//! The system the window runs on, as far as the choice of a GPU goes.

/// The system the window runs on, as far as the choice of a GPU goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    MacOs,
    Windows,
    /// Linux and any other.
    Other,
}

impl System {
    /// The system this program is built for.
    pub const fn this() -> System {
        if cfg!(target_os = "macos") {
            System::MacOs
        } else if cfg!(target_os = "windows") {
            System::Windows
        } else {
            System::Other
        }
    }

    /// Whether the window checks that a GPU runs commands before it draws on it ([`selector_with`](crate::graphics::selector_with)): on macOS and Windows.
    /// On Linux the probe would make a device of its own before the window's, which costs time at start, and no GPU there has been found to need it.
    pub const fn probes(self) -> bool {
        matches!(self, System::MacOs | System::Windows)
    }
}
