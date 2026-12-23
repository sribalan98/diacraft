//! The system whose folder rules apply.

/// The system whose folder rules apply. A test names one; the program asks [`Os::this`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    /// Linux and every other system that is not Windows or macOS: the XDG rules.
    Linux,
    MacOs,
    Windows,
}

impl Os {
    /// The system this program was built for.
    pub fn this() -> Os {
        if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::MacOs
        } else {
            Os::Linux
        }
    }
}
