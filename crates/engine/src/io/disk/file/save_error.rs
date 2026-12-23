//! Why a file was not written.

use std::fmt;
use std::path::{Path, PathBuf};

/// Why a file was not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    /// The folder the file is to be in is not there.
    NoFolder,
    /// The system would not let the file or its folder be written.
    Denied,
    /// A folder, a device or a pipe stands where the file is to be.
    NotAFile,
    /// A link stands where the file is to be, and it does not lead to the drawing's own file. A save writes the file it was told to write, and
    /// never the file a link leads to: a path supplied by a program could otherwise replace any file the user can write.
    Link,
    /// A link stands where the file is to be, and what it leads to is not there (or it leads round in a circle).
    DanglingLink,
    /// There is no room left on the disk.
    DiskFull,
    /// A file kept in memory ([`crate::memfs`]) has no room: the memory for it could not be had, or the store holds as much as it may.
    NoRoom,
    /// Anything else the system said.
    Failed,
    /// The automation roots in force do not let this path be written (`file_access`).
    Refused(crate::file_access::Refusal),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::NoFolder => write!(f, "the folder does not exist"),
            SaveError::Denied => write!(f, "the file or its folder cannot be written: permission was refused, or the file is read-only"),
            SaveError::NotAFile => write!(f, "a folder, a device or a pipe stands where the file should be"),
            SaveError::Link => {
                write!(f, "a link stands where the file should be, and it does not lead to this drawing's own file; name the file itself")
            }
            SaveError::DanglingLink => write!(f, "a link stands where the file should be, and it leads nowhere"),
            SaveError::DiskFull => write!(f, "the disk is full"),
            SaveError::NoRoom => write!(f, "there is not enough memory to hold the file"),
            SaveError::Failed => write!(f, "the file could not be written"),
            SaveError::Refused(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for SaveError {}

/// The file a save to `path` writes, judged **before anything is written** (a security rule: `file.save_as` is reachable from the control
/// channel and MCP, where a program names the path).
///
/// * A path that names nothing yet is a new file: itself.
/// * A regular file is itself.
/// * **A link is never followed to a file the caller did not name.** The path itself is looked at (`symlink_metadata`), not what it leads to.
///   A link is allowed only when it leads to `own`, the file this drawing was opened from or last saved to (so a drawing opened through a
///   link saves through it, and the link stays a link); the answer is then the file it leads to, with its real name, so that the caller can
///   check that file's extension and the write cannot follow another link swapped in meanwhile. Any other link is [`SaveError::Link`], and a link
///   that leads nowhere is [`SaveError::DanglingLink`].
/// * A folder, a device or a pipe is [`SaveError::NotAFile`].
pub fn save_target(path: &Path, own: Option<&Path>) -> Result<PathBuf, SaveError> {
    // A file in memory is itself, whether it is there or not: no link, folder or device can stand where it is.
    if crate::memfs::active() {
        return Ok(path.to_path_buf());
    }
    // Roots in force: the name is judged first, before anything of what is at it is looked at (a path outside every write root is told as that and no more), and the file the
    // rules below settle on is judged again. The real paths are for the write ([`write_target`]); the answer is the target as it has always been.
    let writable = |at: &Path| crate::file_access::allow(at, crate::file_access::Access::Write).map(drop).map_err(SaveError::Refused);
    writable(path)?;
    let target = save_target_unchecked(path, own)?;
    writable(&target)?;
    Ok(target)
}

/// [`save_target`]'s rules for the file a save writes, with no roots asked.
fn save_target_unchecked(path: &Path, own: Option<&Path>) -> Result<PathBuf, SaveError> {
    let meta = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(path.to_path_buf()),
        Err(e) => return Err(classify_save(&e)),
    };
    if meta.file_type().is_symlink() {
        let target = std::fs::canonicalize(path).map_err(|_| SaveError::DanglingLink)?;
        let is_own = own.and_then(|o| std::fs::canonicalize(o).ok()).is_some_and(|o| o == target);
        if !is_own {
            return Err(SaveError::Link);
        }
        return if std::fs::metadata(&target).is_ok_and(|m| m.is_file()) { Ok(target) } else { Err(SaveError::NotAFile) };
    }
    if meta.is_file() { Ok(path.to_path_buf()) } else { Err(SaveError::NotAFile) }
}

fn classify_save(e: &std::io::Error) -> SaveError {
    match e.kind() {
        std::io::ErrorKind::NotFound => SaveError::NoFolder,
        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::ReadOnlyFilesystem => SaveError::Denied,
        std::io::ErrorKind::StorageFull => SaveError::DiskFull,
        std::io::ErrorKind::IsADirectory | std::io::ErrorKind::NotADirectory => SaveError::NotAFile,
        _ => SaveError::Failed,
    }
}

/// Writes `bytes` to `target` (the answer of [`save_target`]) so that the file is never half written: they go to a temporary file in the same
/// folder, which is flushed and then renamed over `target`. Whatever fails, the file that was at `target` is as it was, and the temporary file is
/// removed. An existing file keeps its permissions. No message holds the path or the system's own words, which carry it.
pub fn write_target(target: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    if crate::memfs::active() {
        return crate::memfs::write(target, bytes);
    }
    // Roots in force: the file is judged again now, after the work of making it, and written at its folder's real path and its own name, so that what is written is the file that was
    // judged. **A link that stands at the name by now is refused** (`Refusal::Swapped`), and never written through: the answer of `save_target` is never a link (the drawing's own file,
    // reached by a link, is the file the link leads to), so a link here was put there since.
    let real = crate::file_access::allow_entry(target, crate::file_access::Access::Write).map_err(SaveError::Refused)?;
    diacraft_prefs::written(craft_atomic::atomic_write(&real, bytes)).map_err(|e| classify_save(&e))
}

/// [`save_target`] and then [`write_target`]: what a save to `path` does.
pub fn save_file(path: &Path, bytes: &[u8], own: Option<&Path>) -> Result<(), SaveError> {
    let target = save_target(path, own)?;
    write_target(&target, bytes)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/file/save_error/tests.rs"]
mod tests;
