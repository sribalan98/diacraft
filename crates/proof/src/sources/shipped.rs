//! Where the language packs of an installed DiaCraft are, from the place of the running program.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// The environment variable that names the folder of the packs, for a command line away from the application, tests and development.
const DIR_VARIABLE: &str = "DIACRAFT_LANGUAGE_PACKS_DIR";

/// The folders that may hold the packs beside a program, in the order they are looked for: beside the program itself (the Windows downloads, the Linux archive's folder
/// and a development build), under `../share/diacraft` (a Linux package, an AppImage and `install.sh`), and in the resources of the macOS application, from the app's
/// program and from the command line beside the app.
const BESIDE: [&str; 4] =
    ["language-packs", "../share/diacraft/language-packs", "../Resources/language-packs", "DiaCraft.app/Contents/Resources/language-packs"];

/// The folder of the packs in the application of a Mac that is installed for everybody. A person's own Applications folder holds the same under their home folder.
const MAC_APPLICATION: &str = "/Applications/DiaCraft.app/Contents/Resources/language-packs";

/// The first of the folders beside a program in `program_dir` that is there, or none.
pub fn packs_beside(program_dir: &Path) -> Option<PathBuf> {
    BESIDE.iter().map(|folder| program_dir.join(folder)).find(|folder| folder.is_dir())
}

/// The packs of the running program, for [`crate::Sources::set_folders`]: the folder `DIACRAFT_LANGUAGE_PACKS_DIR` names, else the first that is there of those the
/// program's place gives. None in a browser, and where the download or the build has none (an MCP bundle).
pub fn installed_packs_dir() -> Option<PathBuf> {
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    let variable = std::env::var_os(DIR_VARIABLE);
    let program = std::env::current_exe().ok();
    let home = std::env::var_os("HOME");
    let folders = places(variable.as_deref(), program.as_deref().and_then(Path::parent), std::env::consts::OS, home.as_deref());
    folders.into_iter().find(|folder| folder.is_dir())
}

/// Every folder that may hold the packs, in the order they are looked for: the one [`DIR_VARIABLE`] names (`variable`), those beside the program in `program_dir`,
/// then, in a build for macOS (`target`, as `std::env::consts::OS` names it), DiaCraft.app in /Applications and in the Applications folder of `home`, for a command
/// line copied away from the application. A `variable` that is empty, and a `home` that is empty or not absolute, name no folder.
fn places(variable: Option<&OsStr>, program_dir: Option<&Path>, target: &str, home: Option<&OsStr>) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = variable.filter(|value| !value.is_empty()).map(PathBuf::from).into_iter().collect();
    if let Some(program_dir) = program_dir {
        found.extend(BESIDE.iter().map(|folder| program_dir.join(folder)));
    }
    if target == "macos" {
        found.push(PathBuf::from(MAC_APPLICATION));
        let home = home.map(Path::new).filter(|home| home.is_absolute());
        found.extend(home.map(|home| home.join(MAC_APPLICATION.trim_start_matches('/'))));
    }
    found
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/proof/src/sources/shipped/tests.rs"]
mod tests;
