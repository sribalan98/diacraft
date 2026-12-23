//! Where the Hunspell dictionaries a person adds are kept: a folder of their own for the `.aff` and `.dic` pairs, which are large and do not roam.
//!
//! It is the platform's data folder (`$XDG_DATA_HOME/diacraft/dictionaries` or `~/.local/share/diacraft/dictionaries`, `~/Library/Application Support/diacraft/dictionaries`,
//! `%LOCALAPPDATA%\diacraft\dictionaries`); a settings folder the person or a program named (`DIACRAFT_CONFIG_DIR`, a portable folder) holds them beside `config.toml`; and a
//! run that keeps no settings (`DIACRAFT_NO_PREFS`, an empty `DIACRAFT_CONFIG_DIR`, a test) has none.

use std::path::{Path, PathBuf};

use craft_settings::paths::{self, Rule};
use craft_settings::{Location, Probe, Settings};

use crate::disk::{location_for, settings_place};
use crate::sections::EnginePrefs;

/// The name of the folder.
const FOLDER: &str = "dictionaries";

/// The folder for the dictionaries the person adds, for settings opened at `location` with `probe`, `data` being the platform's data folder of DiaCraft. `None` for a run that
/// keeps nothing, and for a platform that names no data folder.
pub fn dictionaries_dir(location: &Location, probe: &Probe, data: Option<&Path>) -> Option<PathBuf> {
    let resolved = settings_place(location, probe)?;
    match resolved.rule {
        Rule::Memory | Rule::Isolated(_) => None,
        Rule::Override | Rule::EnvVar(_) | Rule::Portable => resolved.dir.map(|beside| beside.join(FOLDER)),
        Rule::Platform | Rule::Fallback => data.filter(|p| p.is_absolute()).map(|data| data.join(FOLDER)),
    }
}

/// [`dictionaries_dir`] as this process's environment names it.
pub fn dictionaries_dir_from_env() -> Option<PathBuf> {
    let location = location_for(&|key| std::env::var_os(key));
    dictionaries_dir(&location, &Probe::default(), paths::data_dir(<EnginePrefs as Settings>::APP_ID).as_deref())
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/prefs/src/dictionaries_dir/tests.rs"]
mod tests;
