//! Where the folder of My Shapes is on the desktop, as a pure function of the environment a probe gives.

use std::path::{Path, PathBuf};

use craft_settings::paths::Rule;
use craft_settings::{Location, Probe};

use super::name::FOLDER_NAME;
use crate::disk::settings_place;

/// Why the folder is where it is, or why there is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MyShapesRule {
    /// `DIACRAFT_NO_PREFS` is set: My Shapes is kept in memory for the run.
    NoPrefs,
    /// The profile is in memory, or `DIACRAFT_CONFIG_DIR` is empty: My Shapes is kept in memory for the run.
    Isolated,
    /// In the folder the person chose for the settings (`DIACRAFT_CONFIG_DIR`, portable mode, a folder the program names).
    BesideConfig,
    /// In the platform's Documents folder, as `DiaCraft/My Shapes`.
    Documents,
    /// The platform's Documents folder could not be found: My Shapes is kept in memory for the run.
    NoDocumentsFolder,
}

/// Where My Shapes goes: a folder, or none, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MyShapesPlace {
    /// The folder; `None`: My Shapes is kept in memory for the run.
    pub dir: Option<PathBuf>,
    pub rule: MyShapesRule,
}

impl std::fmt::Display for MyShapesRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            MyShapesRule::NoPrefs => "DIACRAFT_NO_PREFS is set: My Shapes is kept for this run only",
            MyShapesRule::Isolated => "the settings are in memory only: My Shapes is kept for this run only",
            MyShapesRule::BesideConfig => "beside the settings, in the folder chosen for them",
            MyShapesRule::Documents => "in the Documents folder, in DiaCraft's My Shapes folder",
            MyShapesRule::NoDocumentsFolder => "the Documents folder could not be found: My Shapes is kept for this run only",
        })
    }
}

/// An absolute path, or nothing: a relative or empty one is ignored (the rule every folder here follows).
fn absolute(path: Option<&Path>) -> Option<PathBuf> {
    path.filter(|p| !p.as_os_str().is_empty() && p.is_absolute()).map(Path::to_path_buf)
}

/// Where the folder of My Shapes is, for settings opened at `location` with `probe` and `documents` the platform's Documents folder. It reads only what `probe` gives, and
/// the program passes `dirs::document_dir()` for `documents`, so that a test names a folder of its own.
pub fn my_shapes_dir(location: &Location, probe: &Probe, documents: Option<&Path>) -> MyShapesPlace {
    let Some(resolved) = settings_place(location, probe) else { return MyShapesPlace { dir: None, rule: MyShapesRule::NoPrefs } };
    match resolved.rule {
        Rule::Memory | Rule::Isolated(_) => MyShapesPlace { dir: None, rule: MyShapesRule::Isolated },
        Rule::Override | Rule::EnvVar(_) | Rule::Portable => {
            MyShapesPlace { dir: resolved.dir.map(|beside| beside.join(FOLDER_NAME)), rule: MyShapesRule::BesideConfig }
        }
        Rule::Platform | Rule::Fallback => match absolute(documents) {
            Some(base) => MyShapesPlace { dir: Some(base.join("DiaCraft").join(FOLDER_NAME)), rule: MyShapesRule::Documents },
            None => MyShapesPlace { dir: None, rule: MyShapesRule::NoDocumentsFolder },
        },
    }
}
