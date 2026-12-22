//! How to open the store on the desktop.

use craft_settings::{Location, Probe};

use super::Os;

/// How to open the store on the desktop.
pub struct RecentOptions {
    /// Where the settings are (the same [`Location`] the profile was opened with).
    pub location: Location,
    /// What the folder rules look at. A test gives its own.
    pub probe: Probe,
    /// Whose folder rules apply.
    pub os: Os,
}

impl RecentOptions {
    /// The options for `location`, the real environment and this system.
    pub fn new(location: Location) -> RecentOptions {
        RecentOptions { location, probe: Probe::default(), os: Os::this() }
    }

    /// What the folder rules look at.
    #[must_use]
    pub fn probe(mut self, probe: Probe) -> RecentOptions {
        self.probe = probe;
        self
    }

    /// Whose folder rules apply.
    #[must_use]
    pub fn os(mut self, os: Os) -> RecentOptions {
        self.os = os;
        self
    }
}
