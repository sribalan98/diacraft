//! Why the list is where it is, or why there is none.

/// Why the list is where it is, or why there is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecentRule {
    /// `DIACRAFT_NO_PREFS` is set: no list at all.
    NoPrefs,
    /// The profile is in memory, or `DIACRAFT_CONFIG_DIR` is empty: no list at all.
    Isolated,
    /// Beside `config.toml`, in the folder the person chose (`DIACRAFT_CONFIG_DIR`, portable mode, a folder the program names).
    BesideConfig,
    /// The platform's folder for state.
    StateFolder,
    /// The platform's folder for state could not be found (no home folder, no `%LOCALAPPDATA%`): the list lives for the run.
    NoStateFolder,
}

impl std::fmt::Display for RecentRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            RecentRule::NoPrefs => "DIACRAFT_NO_PREFS is set: no list of recent drawings is kept",
            RecentRule::Isolated => "the settings are in memory only: no list of recent drawings is kept",
            RecentRule::BesideConfig => "beside the settings, in the folder chosen for them",
            RecentRule::StateFolder => "the platform's folder for state",
            RecentRule::NoStateFolder => "the platform's folder for state could not be found: the list of recent drawings lives for this run only",
        })
    }
}
