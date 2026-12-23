//! Where the built-in masters outside the basic set come from.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use crate::stencil::MasterSpec;

use super::{Fetched, Files, Held, in_files};

/// The environment variable that names the folder of stencil files, for tests and development.
pub const DIR_VARIABLE: &str = "DIACRAFT_STENCILS_DIR";

/// The folder of the stencil files in the application of a Mac that is installed for everybody. A person's own Applications folder holds the same under their home folder.
const MAC_APPLICATION: &str = "/Applications/DiaCraft.app/Contents/Resources/stencils";

/// Whether this build holds the tables of the stencils outside the basic set.
const HAS_TABLES: bool = cfg!(feature = "stencil-tables");

/// The files the page of a browser build fetched: one for the process, so that its sessions share them.
static WEB_FETCHED: LazyLock<Arc<Fetched>> = LazyLock::new(Arc::default);

/// Where the built-in masters outside the basic set come from.
#[derive(Clone, Debug)]
pub enum Provider {
    /// Each master is built from the tables.
    Tables,
    /// Each master is read from the stencil files of a folder.
    Files(Arc<Files>),
    /// Each master is read from a stencil file that the page fetched and handed over.
    Fetched(Arc<Fetched>),
    /// No master outside the basic set can be had.
    Missing,
}

impl Provider {
    /// The provider that reads the stencil files of the folder `dir`.
    pub fn files(dir: impl Into<PathBuf>) -> Provider {
        Provider::Files(Arc::new(Files { dir: dir.into(), loaded: Mutex::default() }))
    }

    /// A provider of the files a page fetches, with none fetched yet: what the browser has (its own is made once for the process), and what a test of the browser's flow chooses.
    pub fn fetched() -> Provider {
        Provider::Fetched(Arc::default())
    }

    /// How this provider has `spec`.
    pub(super) fn held(&self, spec: &MasterSpec) -> Held<'_> {
        let Some(found) = in_files().get(spec.id) else { return Held::Built };
        match self {
            Provider::Tables if HAS_TABLES => Held::Built,
            Provider::Files(files) => Held::Read(files, found),
            Provider::Fetched(fetched) => Held::Fetch(fetched, found),
            Provider::Tables | Provider::Missing => Held::Not(found),
        }
    }
}

impl Default for Provider {
    /// The process's own provider, chosen once, so that sessions share what it has read.
    fn default() -> Provider {
        static CHOSEN_ONCE: LazyLock<Provider> = LazyLock::new(|| {
            let variable = std::env::var_os(DIR_VARIABLE).filter(|value| !value.is_empty());
            if HAS_TABLES && variable.is_none() {
                return Provider::Tables;
            }
            if cfg!(target_arch = "wasm32") {
                return Provider::Fetched(Arc::clone(&WEB_FETCHED));
            }
            let program = std::env::current_exe().ok();
            let home = std::env::var_os("HOME");
            Provider::files(find_folder(variable.as_deref(), program.as_deref().and_then(Path::parent), std::env::consts::OS, home.as_deref()))
        });
        CHOSEN_ONCE.clone()
    }
}

/// The folders the stencil files may be in, in the order they are looked for: the one [`DIR_VARIABLE`] names (`variable`), then those beside the program whose folder is
/// `program` (the Windows installer and zip, and a development build; Linux packages; inside the macOS application; and the command line beside the application), then, in a
/// build for macOS (`target`, as `std::env::consts::OS` names it), DiaCraft.app in /Applications and in the Applications folder of `home`, for a command line copied away
/// from the application. A `home` that is empty or not absolute names no folder.
pub fn candidates(variable: Option<&OsStr>, program: Option<&Path>, target: &str, home: Option<&OsStr>) -> Vec<PathBuf> {
    let mut found = Vec::with_capacity(7);
    found.extend(variable.filter(|value| !value.is_empty()).map(PathBuf::from));
    if let Some(program) = program {
        found.push(program.join("stencils"));
        found.push(program.join("../share/diacraft/stencils"));
        found.push(program.join("../Resources/stencils"));
        found.push(program.join("DiaCraft.app/Contents/Resources/stencils"));
    }
    if target == "macos" {
        found.push(PathBuf::from(MAC_APPLICATION));
        let home = home.map(Path::new).filter(|home| home.is_absolute());
        found.extend(home.map(|home| home.join(MAC_APPLICATION.trim_start_matches('/'))));
    }
    found
}

/// The folder of [`candidates`] the stencil files are read from: the first that exists, else the one a person is told to look in (the variable's, else the one the installation the
/// program is in has; on a Mac, for a program outside an application, the one in /Applications).
fn find_folder(variable: Option<&OsStr>, program: Option<&Path>, target: &str, home: Option<&OsStr>) -> PathBuf {
    if let Some(there) = candidates(variable, program, target, home).into_iter().find(|folder| folder.is_dir()) {
        return there;
    }
    if let Some(named) = variable.filter(|value| !value.is_empty()) {
        return PathBuf::from(named);
    }
    let Some(program) = program else { return PathBuf::from("stencils") };
    let beside = program.parent().unwrap_or(program);
    match program.file_name().and_then(OsStr::to_str) {
        Some("MacOS") => beside.join("Resources/stencils"),
        _ if target == "macos" => PathBuf::from(MAC_APPLICATION),
        Some("bin") => beside.join("share/diacraft/stencils"),
        _ => program.join("stencils"),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/provider/tests.rs"]
mod tests;
