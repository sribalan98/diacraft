//! The folders automation may read and write; a kind with no root grants no access of its kind.

use super::PROBES;
#[cfg(target_os = "linux")]
use super::linux_real_path;
use super::{Access, Refusal, Root, barred, inside, is_the_file_at};
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

/// The most bytes of text a path may have: the longest the systems name (Windows' 32,767 characters). A path of more is refused before the file system is asked anything.
pub const MOST_PATH_BYTES: usize = 32 * 1024;

/// The most parts a path may have (`a/b/c` has three) once it is absolute. The system's own limit on a path is lower on every system but Windows, so no real path
/// is refused for this; it bounds the walk a hostile one costs.
pub const MOST_COMPONENTS: usize = 4096;

/// The most roots of one kind: more is a mistake in the command line, not a list.
pub const MOST_ROOTS: usize = 64;

/// The folders automation may read and write; a kind with no root grants no access of its kind.
#[derive(Debug)]
pub struct AutomationRoots {
    pub(super) read: Vec<Root>,
    write: Vec<Root>,
}

/// Why a path could not be resolved.
enum Unresolvable {
    /// Refused before the file system was asked anything.
    Unusable,
    /// The file system could not say where it leads.
    Failed,
}

impl AutomationRoots {
    /// The roots `read` and `write`, which must be existing folders (one given twice counts once, and at most [`MOST_ROOTS`] of a kind are taken);
    /// `None` when there are none of either kind: nothing is confined then.
    pub fn new(read: &[&Path], write: &[&Path]) -> Result<Option<Arc<AutomationRoots>>, String> {
        if read.is_empty() && write.is_empty() {
            return Ok(None);
        }
        Ok(Some(Arc::new(AutomationRoots { read: open_all(read, Access::Read)?, write: open_all(write, Access::Write)? })))
    }

    pub(super) fn of(&self, access: Access) -> &[Root] {
        match access {
            Access::Read => &self.read,
            Access::Write => &self.write,
        }
    }

    /// The real path to use for `access` to `path`, or why it is refused: `path` made absolute with its `..` and links followed, and for a file that is not there yet its folder's real
    /// path and its name. It lies inside a root of the kind, or this is an `Err`.
    pub fn check(&self, path: &Path, access: Access) -> Result<PathBuf, Refusal> {
        let roots = self.of(access);
        // Judged by its text before the roots are asked or the file system is looked at: asking about a share or device opens it.
        if barred(path, roots) {
            return Err(Refusal::Outside(access));
        }
        if roots.is_empty() {
            return Err(Refusal::NotGranted(access));
        }
        match resolve(path) {
            Ok(real) if roots.iter().any(|r| inside(&real, &r.resolved)) => Ok(real),
            Ok(_) => Err(Refusal::Outside(access)),
            Err(Unresolvable::Unusable) => Err(Refusal::Unusable),
            // Why a path cannot be resolved says what is there, so it is told only for a path whose name puts it inside a root: any other is outside, as it is when it resolves.
            Err(Unresolvable::Failed) if lexically_inside(path, roots) => Err(Refusal::Unresolved(access)),
            Err(Unresolvable::Failed) => Err(Refusal::Outside(access)),
        }
    }

    /// [`AutomationRoots::check`] for the file a write makes or replaces, **with the file's own name kept apart from the real path of its folder**: the answer is the folder's real
    /// path and the name, and **a link standing at the name is [`Refusal::Swapped`]**, so that a write never lands on the file a link leads to, in the name's stead (`check` follows
    /// a link at the end of a path, and a write at what it answers would replace the file the link leads to). A name is judged as `check` judges it first (its words are the
    /// same: outside, unresolved, unusable), and a path with no name (one that ends in `..`) is unusable.
    pub fn check_entry(&self, path: &Path, access: Access) -> Result<PathBuf, Refusal> {
        self.check(path, access)?;
        let Some(name) = path.file_name() else { return Err(Refusal::Unusable) };
        let folder = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        let entry = self.check(folder, access)?.join(name);
        probe();
        match std::fs::symlink_metadata(&entry) {
            Ok(meta) if meta.file_type().is_symlink() => Err(Refusal::Swapped(access)),
            // Not there, or there as itself (or not to be looked at: the write says why it cannot be made).
            _ => Ok(entry),
        }
    }

    /// The folders that may be read, as people read them (links followed, no `\\?\`).
    pub fn read_roots(&self) -> Vec<String> {
        self.read.iter().map(|r| r.shown.clone()).collect()
    }

    /// The folders that may be written, as people read them.
    pub fn write_roots(&self) -> Vec<String> {
        self.write.iter().map(|r| r.shown.clone()).collect()
    }

    /// The roots in a line: `read A, B; write C`, and `none` for a kind with no root.
    pub fn describe(&self) -> String {
        let list = |roots: Vec<String>| if roots.is_empty() { "none".to_owned() } else { roots.join(", ") };
        format!("read {}; write {}", list(self.read_roots()), list(self.write_roots()))
    }

    /// The roots as JSON: `{read: [folder, ..], write: [folder, ..]}`.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({ "read": self.read_roots(), "write": self.write_roots() })
    }

    /// Whether what `file` opened is a file inside a root of the kind. **The system's own answer is the last word where it gives one** (`/proc/self/fd` on Linux): a handle it
    /// places outside every root is refused, and no look at the checked path overrules it, since that look is of another path at another moment. Only where it gives none (macOS,
    /// Windows, a Linux with no `/proc`) is the file's identity asked (see [`verify_by_identity`]).
    pub(super) fn verify(&self, file: &std::fs::File, checked: &Path, access: Access) -> Result<(), Refusal> {
        #[cfg(target_os = "linux")]
        if let Some(real) = linux_real_path(file) {
            return if self.of(access).iter().any(|r| inside(&real, &r.resolved)) { Ok(()) } else { Err(Refusal::Swapped(access)) };
        }
        // No answer from the system: the file at the checked path, which has no link on its way, must be the file that was opened.
        verify_by_identity(file, checked).map_err(|_| Refusal::Swapped(access))
    }
}

/// The roots `paths` name, each opened; at most [`MOST_ROOTS`] given, and one that is named twice is held once.
fn open_all(paths: &[&Path], access: Access) -> Result<Vec<Root>, String> {
    if paths.len() > MOST_ROOTS {
        return Err(format!("at most {MOST_ROOTS} automation {} roots are taken, and {} were given", access.kind(), paths.len()));
    }
    let mut roots: Vec<Root> = Vec::with_capacity(paths.len());
    for path in paths {
        let root = Root::open(path, access)?;
        if !roots.iter().any(|r| r.resolved == root.resolved) {
            roots.push(root);
        }
    }
    Ok(roots)
}

/// The check that needs nothing of the system but the file's identity: the file at `checked` (the real path of a file that was there) must be the file that was opened, **by
/// the file's identity** (the device and the inode on Unix, the volume serial number and the file index on Windows: `same_file::Handle`), and `checked` must still be its own
/// real path, with no link on the way. The size and the modified time are no identity (another file of that size and time put in the place has them too) and are not looked
/// at. Used where the system does not say which file a handle is, and never to overrule an answer it gives. A system that tells no identity (neither Unix nor Windows) refuses.
///
/// **The identity is looked at without following a link at the path** ([`is_the_file_at`]), **before and after the look at the path's real path**: a link that stands at the
/// path at either look is refused as itself, and not followed to the file that was opened, so the one swap that the real-path look cannot see (a link put at the path after it)
/// is seen by the look that comes next, and a link there before it by the look that comes first. What is left is a folder on the way swapped for a link and back between the
/// three looks, which needs two swaps, each timed between two calls: the standard library does not give the real path of a handle, as `/proc` does on Linux, and a stronger look
/// than this one needs a call that is not safe to make.
pub(crate) fn verify_by_identity(file: &std::fs::File, checked: &Path) -> Result<(), Refusal> {
    if is_the_file_at(file, checked) && std::fs::canonicalize(checked).is_ok_and(|now| now == checked) && is_the_file_at(file, checked) {
        Ok(())
    } else {
        Err(Refusal::Swapped(Access::Read))
    }
}

fn probe() {
    PROBES.with(|p| p.set(p.get().saturating_add(1)));
}

/// `path` made absolute with its `..` and links followed; for a path that is not there (yet), its nearest folder that is there resolved and the names below it appended.
fn resolve(path: &Path) -> Result<PathBuf, Unresolvable> {
    let text = path.as_os_str().as_encoded_bytes();
    if text.is_empty() || text.len() > MOST_PATH_BYTES || text.contains(&0) || has_too_many_parts(path) {
        return Err(Unresolvable::Unusable);
    }
    // Checked as given: making `...\NUL` absolute gives the device path `\\.\NUL` on Windows.
    if cfg!(windows) && path.components().any(|c| matches!(c, Component::Normal(n) if is_device_name(&n.to_string_lossy()))) {
        return Err(Unresolvable::Unusable);
    }
    // Windows folds `nope\..` away before the file system is asked: `absolute` does, and so does the system when it opens a path. Every `..` is looked at first, so that one below a
    // folder that is not there is refused here as it is where the system fails it itself.
    if cfg!(windows) && !parent_steps_leave_folders(path, &mut is_a_folder) {
        return Err(Unresolvable::Failed);
    }
    let absolute = std::path::absolute(path).map_err(|_| Unresolvable::Failed)?;
    if has_too_many_parts(&absolute) {
        return Err(Unresolvable::Unusable);
    }
    // The names below the nearest folder that is there, last first.
    let mut missing: Vec<OsString> = Vec::new();
    let mut at: &Path = &absolute;
    loop {
        probe();
        match std::fs::canonicalize(at) {
            Ok(mut found) => {
                found.extend(missing.iter().rev());
                return Ok(found);
            }
            Err(_) => {
                probe();
                match std::fs::symlink_metadata(at) {
                    // There, and its real path cannot be had: a link that leads nowhere (a write would make the file where it points), a loop, no permission, a file with a path below it.
                    Ok(_) => return Err(Unresolvable::Failed),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(_) => return Err(Unresolvable::Failed),
                }
            }
        }
        match (at.components().next_back(), at.parent()) {
            (Some(Component::Normal(name)), Some(parent)) => {
                missing.push(name.to_os_string());
                at = parent;
            }
            // A `..` below a folder that is not there (the system would fail it, so it is never trusted to land inside), or down to the root and it is not there either.
            _ => return Err(Unresolvable::Failed),
        }
    }
}

/// Whether `folder` is a folder that is there (a link to one is). One call to the file system.
fn is_a_folder(folder: &Path) -> bool {
    probe();
    std::fs::metadata(folder).is_ok_and(|meta| meta.is_dir())
}

/// Whether every `..` of `path` steps out of a folder that is there, as `is_folder` says of the part of the path before it. A `..` at the start of a relative path, or at the root,
/// steps out of nothing that has to be looked at. A chain that leaves the same folder again and again asks once, and at most one question is asked of each `..`.
///
/// The system fails `nope/..` where `nope` is not a folder (or is not there); Windows takes it as `.` by the look of the name alone, so there it must be asked.
fn parent_steps_leave_folders(path: &Path, is_folder: &mut dyn FnMut(&Path) -> bool) -> bool {
    let mut at = PathBuf::new();
    // The folder last found to be there.
    let mut found: Option<PathBuf> = None;
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(at.components().next_back(), Some(Component::Normal(_))) {
                    if found.as_deref() != Some(at.as_path()) {
                        if !is_folder(&at) {
                            return false;
                        }
                        found = Some(at.clone());
                    }
                    at.pop();
                } else if !at.has_root() {
                    at.push("..");
                }
            }
            other => at.push(other.as_os_str()),
        }
    }
    true
}

/// Whether `path` has more than [`MOST_COMPONENTS`] parts. Counts no further than the limit.
fn has_too_many_parts(path: &Path) -> bool {
    path.components().take(MOST_COMPONENTS + 1).count() > MOST_COMPONENTS
}

/// Whether the name of `path` (made absolute, its `.` and `..` taken by name and not by what is there) lies in one of `roots`, resolved or as given.
fn lexically_inside(path: &Path, roots: &[Root]) -> bool {
    let Ok(absolute) = std::path::absolute(path) else { return false };
    let mut lexical = PathBuf::new();
    for part in absolute.components() {
        match part {
            Component::ParentDir => {
                lexical.pop();
            }
            Component::CurDir => {}
            other => lexical.push(other.as_os_str()),
        }
    }
    roots.iter().any(|r| inside(&lexical, &r.resolved) || inside(&lexical, &r.given))
}

/// Whether two parts are one. Only a drive prefix is compared without regard to case, and only where `fold_prefix` is set (Windows): folder names are compared as they are,
/// since both paths are real paths by now with the case the file system keeps, and a folder that differs in case alone may be another one (a case-sensitive folder on Windows, a
/// volume on macOS).
pub(super) fn same_component_with(a: Component, b: Component, fold_prefix: bool) -> bool {
    if a == b {
        return true;
    }
    if !fold_prefix || !matches!((a, b), (Component::Prefix(_), Component::Prefix(_))) {
        return false;
    }
    match (a.as_os_str().to_str(), b.as_os_str().to_str()) {
        (Some(a), Some(b)) => a.to_lowercase() == b.to_lowercase(),
        _ => false,
    }
}

/// A Windows device name (`CON`, `NUL`, `COM1`, also with an extension), which names no file.
fn is_device_name(component: &str) -> bool {
    let stem = component.split('.').next().unwrap_or(component).trim_end_matches(' ').to_ascii_uppercase();
    let numbered = |prefix: &str| stem.strip_prefix(prefix).is_some_and(|n| matches!(n, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"));
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CLOCK$" | "CONIN$" | "CONOUT$") || numbered("COM") || numbered("LPT")
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/file_access/automation_roots/tests.rs"]
mod tests;
