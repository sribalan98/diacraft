//! What keeps a copy of a file while the Recycle Bin takes it, and looks for the file there afterwards.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fs::{File, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Listed, Listing, reason};

/// The file of the folder of copies that says where each came from: a line for each, with the time, the file's full path and the copy's name, between tabs.
const INDEX: &str = "index.txt";

/// The index being written anew.
const INDEX_NEW: &str = "index.txt.new";

/// What is locked while a line of the index is added or taken out, so that two windows that delete at once do not write over each other's lines.
const INDEX_LOCK: &str = "index.txt.lock";

/// How long is waited between two tries for the index's lock.
const LOCK_WAIT: Duration = Duration::from_millis(10);

/// The most bytes of the index that are read to take a line out of it: a longer one is left as it is.
const MOST_INDEX_BYTES: u64 = 4 << 20;

/// The most copies counted at the start.
const MOST_COUNTED: usize = 10_000;

/// The longest name of a copy, in characters.
const LONGEST_COPY_NAME: usize = 119;

/// What keeps a copy of a file while the Recycle Bin takes it, and looks for the file there afterwards.
pub(super) struct SafetyNet {
    /// The folder of the copies; `None`: DiaCraft has no folder of its own.
    pub(super) folder: Option<PathBuf>,
    pub(super) listing: Listing,
    /// How many times the index's lock is tried for: [`LOCK_TRIES`].
    pub(super) lock_tries: u32,
}

/// Another program held the index's lock through every try.
struct Busy;

impl SafetyNet {
    /// What the bin holds now, or `None` when it cannot be listed.
    pub(super) fn listed(&self) -> Option<Vec<Listed>> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.listing)())).ok()?.ok()
    }

    /// Copies the file at `path` into the folder of copies under a name of its own, and adds its line to the index. What fails leaves no copy.
    pub(super) fn keep(&self, path: &Path) -> Result<PathBuf, String> {
        let folder = self.folder.as_deref().ok_or_else(|| "DiaCraft has no folder of its own to keep one in".to_owned())?;
        std::fs::create_dir_all(folder).map_err(|e| reason(&e))?;
        let file = path.file_name().ok_or_else(|| "its name could not be read".to_owned())?.to_string_lossy();
        let from = path.parent().map(Path::to_string_lossy).unwrap_or_default();
        let stamp = jiff::Timestamp::now().strftime("%Y%m%dT%H%M%SZ").to_string();
        let mut made = None;
        for n in 1..=100 {
            let copy = folder.join(copy_name(&stamp, &file, &from, n));
            match File::options().write(true).create_new(true).open(&copy) {
                Ok(out) => {
                    made = Some((copy, out));
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(reason(&e)),
            }
        }
        let (copy, mut out) = made.ok_or_else(|| "too many copies of it were made at once".to_owned())?;
        // The bytes are written anew, not with the system's copy, which would give a read-only file's copy its mark and leave it impossible to flush.
        let written = (|| -> std::io::Result<()> {
            let mut source = File::open(path)?;
            let copied = std::io::copy(&mut source, &mut out)?;
            out.sync_all()?;
            if copied != source.metadata()?.len() {
                return Err(std::io::Error::other("the copy is not the size of the file"));
            }
            // The line is added even when the lock is not had: it is what says where the copy came from.
            let _lock = lock_index(folder, self.lock_tries);
            let mut index = File::options().append(true).create(true).open(folder.join(INDEX))?;
            writeln!(index, "{stamp}\t{}\t{}", one_line(path), copy.file_name().unwrap_or_default().to_string_lossy())?;
            index.sync_all()
        })();
        match written {
            Ok(()) => Ok(copy),
            Err(e) => {
                // A copy that did not come out whole is no copy: the file is still in its folder.
                std::fs::remove_file(&copy).ok();
                Err(reason(&e))
            }
        }
    }

    /// Takes the line of `copy` out of the index. A line that stays says where a copy that is gone came from, which does no harm: it stays when another window holds the
    /// index's lock through every try.
    fn unlist(&self, copy: &Path) {
        self.unlist_with(copy, || {});
    }

    /// [`SafetyNet::unlist`], running `between` once the index has been read and before it is written anew: where a test lets another window add a line.
    fn unlist_with(&self, copy: &Path, between: impl FnOnce()) {
        let (Some(folder), Some(name)) = (self.folder.as_deref(), copy.file_name()) else { return };
        // Held from the read to the rename: a line another window adds in between would be lost.
        let Ok(_lock) = lock_index(folder, self.lock_tries) else { return };
        let index = folder.join(INDEX);
        if !std::fs::metadata(&index).is_ok_and(|found| found.len() <= MOST_INDEX_BYTES) {
            return;
        }
        let Ok(text) = std::fs::read_to_string(&index) else { return };
        let name = name.to_string_lossy();
        let rest: String = text.lines().filter(|line| line.rsplit('\t').next() != Some(&*name)).flat_map(|line| [line, "\n"]).collect();
        between();
        if rest.is_empty() {
            std::fs::remove_file(&index).ok();
            return;
        }
        let new = folder.join(INDEX_NEW);
        if std::fs::write(&new, rest).is_ok() {
            std::fs::rename(&new, &index).ok();
        }
    }

    /// Removes a copy that is no longer needed: the file is in the bin, or was never moved. A copy that cannot be removed stays, and the next start tells of it.
    pub(super) fn forget(&self, copy: &Path) {
        if std::fs::remove_file(copy).is_ok() {
            self.unlist(copy);
        }
    }

    /// Whether the bin now shows the file `name` of the folder `folder`: an item that was not in it before the move (`before`), deleted at or after `since`.
    pub(super) fn shows(&self, name: &OsStr, folder: &Path, before: &HashSet<OsString>, since: i64) -> bool {
        let Some(items) = self.listed() else { return false };
        // The bin keeps whole seconds, and a clock's two readings may stand on either side of one.
        items.iter().any(|item| {
            !before.contains(&item.id) && item.deleted >= since.saturating_sub(2) && same_name(&item.name, name) && same_folder(&item.folder, folder)
        })
    }

    /// Deletes a copy for good, when the person said so: only a file of the folder of copies.
    pub(super) fn delete(&self, copy: &Path) -> Result<(), String> {
        let ours = self.folder.as_deref().is_some_and(|folder| copy.parent() == Some(folder))
            && copy.file_name().is_some_and(|name| !is_index_file(name))
            && std::fs::symlink_metadata(copy).is_ok_and(|found| found.is_file());
        if !ours {
            return Err("it is not one of DiaCraft's copies".to_owned());
        }
        std::fs::remove_file(copy).map_err(|e| reason(&e))?;
        self.unlist(copy);
        Ok(())
    }

    /// How many copies the folder holds, and the folder; `None` when it holds none.
    pub(super) fn kept(&self) -> Option<(usize, PathBuf)> {
        let folder = self.folder.as_deref()?;
        let count = std::fs::read_dir(folder)
            .ok()?
            .take(MOST_COUNTED)
            .flatten()
            .filter(|entry| !is_index_file(&entry.file_name()) && entry.file_type().is_ok_and(|kind| kind.is_file()))
            .count();
        (count > 0).then(|| (count, folder.to_path_buf()))
    }
}

/// The lock on the index in `folder`, held until the answer is dropped (closing the file lets go of it): `None` where it cannot be had at all (the file cannot be made,
/// the file system has no locks), and [`Busy`] where another holds it still after `tries` tries.
fn lock_index(folder: &Path, tries: u32) -> Result<Option<File>, Busy> {
    let Ok(file) = File::options().create(true).truncate(false).write(true).open(folder.join(INDEX_LOCK)) else { return Ok(None) };
    for _ in 0..tries {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(TryLockError::WouldBlock) => std::thread::sleep(LOCK_WAIT),
            Err(TryLockError::Error(_)) => return Ok(None),
        }
    }
    Err(Busy)
}

/// A path on one line of the index.
fn one_line(path: &Path) -> String {
    path.to_string_lossy().chars().map(|c| if c.is_control() { '?' } else { c }).collect()
}

/// Whether `name`, of a file in the folder of copies, is one of the index's files and not a copy.
fn is_index_file(name: &OsStr) -> bool {
    name == INDEX || name == INDEX_NEW || name == INDEX_LOCK
}

/// Whether two names are one file's, as Windows reads them: with the case ignored.
fn same_name(a: &OsStr, b: &OsStr) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// Whether the folder the bin gives for an item is the folder the file was in: the bin writes it as the shell is given it, and the whole path of `canonicalize` begins with
/// `\\?\`.
fn same_folder(listed: &Path, folder: &Path) -> bool {
    let plain = |path: &Path| {
        let text = path.to_string_lossy().replace('/', r"\");
        text.strip_prefix(r"\\?\").unwrap_or(&text).trim_end_matches('\\').to_lowercase()
    };
    plain(listed) == plain(folder)
}

/// The name of a copy of the file `file` of the folder `folder`, made at `stamp`: when, the file's name and eight hex digits of its folder, in under 120 characters, with
/// the file's type kept so that the copy opens. `n` tells copies of one second apart.
fn copy_name(stamp: &str, file: &str, folder: &str, n: u32) -> String {
    let clean: String = file.chars().filter(|c| !c.is_control()).collect();
    let (stem, kind) = match clean.rsplit_once('.') {
        Some((stem, kind)) if !stem.is_empty() && kind.chars().count() < 20 => (stem, format!(".{kind}")),
        _ => (clean.as_str(), String::new()),
    };
    let again = if n > 1 { format!("-{n}") } else { String::new() };
    // FNV-1a, 32 bits: the same folder gives the same digits in every build.
    let hash = folder.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    // The stamp, two `_`, eight digits, the number and the type take their room first.
    let fixed = stamp.chars().count().saturating_add(10).saturating_add(again.len()).saturating_add(kind.chars().count());
    let stem: String = stem.chars().take(LONGEST_COPY_NAME.saturating_sub(fixed)).collect();
    format!("{stamp}_{stem}_{hash:08x}{again}{kind}")
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/system_bin/safety_net/tests.rs"]
mod tests;
