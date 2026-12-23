//! The folder of one run, made for it alone and removed when it is dropped, with the `.diacraft` file in it.

use std::path::{Path, PathBuf};

use crate::Failure;
use crate::export::describe;

/// The folder of one run, made for it alone and removed when it is dropped, with the `.diacraft` file in it. It is made in the system's temporary folder (`TMPDIR`), with a name that holds
/// the process's id and is never one that was there already, and with a mode that only its maker can use.
pub(super) struct Scratch(PathBuf);

impl Scratch {
    pub(super) fn new() -> Result<Scratch, Failure> {
        let base = std::env::temp_dir();
        for attempt in 0..64u32 {
            let dir = base.join(format!("diacraft-cli-via-{}-{attempt}", std::process::id()));
            match make_private_folder(&dir) {
                Ok(()) => return Ok(Scratch(dir)),
                // A folder that was there is never used: it is not ours.
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(Failure::Message(format!("cannot make a scratch folder: {}", describe(&e)))),
            }
        }
        Err(Failure::Message("cannot make a scratch folder: every name tried was taken".to_owned()))
    }

    /// The path of a file in the folder, as the text a command takes.
    pub(super) fn file(&self, name: &str) -> Result<String, Failure> {
        self.0.join(name).to_str().map(str::to_owned).ok_or_else(|| Failure::Message("the scratch folder's path is not text".to_owned()))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // The folder is litter at worst: a failure here has nobody to be told to.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(unix)]
fn make_private_folder(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o700).create(dir)
}

#[cfg(not(unix))]
fn make_private_folder(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir(dir)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/apps/diacraft-cli/src/roundtrip/native/scratch/tests.rs"]
mod tests;
