//! What the command line and the environment ask of the roots: `--automation-read-root` and `--automation-write-root` (each given as many times as there are folders), and
//! `DIACRAFT_AUTOMATION_READ_ROOT` and `DIACRAFT_AUTOMATION_WRITE_ROOT` for a program started where its flags cannot be written (a desktop entry, an MCP client's settings).
//!
//! Both programs read them the same way, so the words and the rules are in one place: a flag is `--flag FOLDER` or `--flag=FOLDER`; the environment holds a list written as `PATH`
//! is (`:` between folders on Unix, `;` on Windows); **a flag of a kind wins over the environment for that kind**, and a kind that is given by neither has no root, which grants no access
//! of its kind. [`RootRequest::open`] makes the roots, and a folder that is not there is an error that stops the program before it serves anything.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{AutomationRoots, MOST_ROOTS};

/// The flag that names a folder automation may read.
pub const READ_FLAG: &str = "--automation-read-root";

/// The flag that names a folder automation may write.
pub const WRITE_FLAG: &str = "--automation-write-root";

/// The variable that lists the folders automation may read, when no [`READ_FLAG`] is given.
pub const READ_ENV: &str = "DIACRAFT_AUTOMATION_READ_ROOT";

/// The variable that lists the folders automation may write, when no [`WRITE_FLAG`] is given.
pub const WRITE_ENV: &str = "DIACRAFT_AUTOMATION_WRITE_ROOT";

/// The folders asked for, as they were given: not yet looked at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RootRequest {
    read: Vec<PathBuf>,
    write: Vec<PathBuf>,
}

impl RootRequest {
    /// Takes `arg` if it is one of the two flags, with its folder: `--flag FOLDER` (the folder is the next of `rest`) or `--flag=FOLDER`. `Ok(false)` when `arg` is not
    /// one of them. A flag with no folder, with an empty one or given more than [`MOST_ROOTS`] times is an error in words.
    pub fn flag(&mut self, arg: &str, rest: &mut std::slice::Iter<'_, String>) -> Result<bool, String> {
        for (name, list) in [(READ_FLAG, &mut self.read), (WRITE_FLAG, &mut self.write)] {
            let value = if arg == name {
                rest.next().map(String::as_str).ok_or_else(|| format!("{name} needs a folder"))?
            } else if let Some(value) = arg.strip_prefix(name).and_then(|tail| tail.strip_prefix('=')) {
                value
            } else {
                continue;
            };
            if value.is_empty() {
                return Err(format!("{name} needs a folder, and the one given is empty"));
            }
            if list.len() >= MOST_ROOTS {
                return Err(format!("{name} was given more than {MOST_ROOTS} times"));
            }
            list.push(PathBuf::from(value));
            return Ok(true);
        }
        Ok(false)
    }

    /// Whether no folder was asked for.
    pub fn is_empty(&self) -> bool {
        self.read.is_empty() && self.write.is_empty()
    }

    /// The folders asked for reading.
    pub fn read(&self) -> &[PathBuf] {
        &self.read
    }

    /// The folders asked for writing.
    pub fn write(&self) -> &[PathBuf] {
        &self.write
    }

    /// The request with the environment's folders for each kind that no flag gave. An empty entry in a list is left out: `PATH` reads it as the current folder, and a root
    /// must never be that by a slip of a colon.
    #[must_use]
    pub fn with_environment(mut self, read: Option<&OsStr>, write: Option<&OsStr>) -> RootRequest {
        if self.read.is_empty() {
            self.read = listed(read);
        }
        if self.write.is_empty() {
            self.write = listed(write);
        }
        self
    }

    /// The roots the request makes: each folder must be there ([`AutomationRoots::new`]); `None` when none were asked for.
    pub fn open(&self) -> Result<Option<Arc<AutomationRoots>>, String> {
        let read: Vec<&Path> = self.read.iter().map(PathBuf::as_path).collect();
        let write: Vec<&Path> = self.write.iter().map(PathBuf::as_path).collect();
        AutomationRoots::new(&read, &write)
    }
}

/// The folders of an environment list, at most one more than a kind may have (so that too many is told by [`RootRequest::open`] and not cut off in silence).
fn listed(value: Option<&OsStr>) -> Vec<PathBuf> {
    value.map(|v| std::env::split_paths(v).filter(|p| !p.as_os_str().is_empty()).take(MOST_ROOTS + 1).collect()).unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/file_access/request/tests.rs"]
mod tests;
