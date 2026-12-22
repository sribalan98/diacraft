//! The folders automation may read and write: `diacraft-cli mcp` and `diacraft --control` with `--automation-read-root` and `--automation-write-root`
//! keep the files an agent's commands reach to the folders the person granted ([`AutomationRoots`]). The rules and their words are `docs/mcp.md`
//! "Keeping files to the folders you grant"; what they leave open is in `docs/gaps.md` (A2, A5, A7, A8).
//!
//! **Every file a command names goes through this module**: each function of `crate::file` asks [`allow`] (a write [`allow_entry`]) before it looks
//! at the path, and reads or writes the real path it is given; a read looks at the handle it opened ([`verify_opened`]). A path is resolved before it
//! is compared with the roots, by whole components; a hostile one costs a bounded walk ([`MOST_PATH_BYTES`], [`MOST_COMPONENTS`], `probes_made`);
//! and automation is refused a network or device path before the file system is asked anything. A refusal names the rule and the flag, never the path
//! ([`Refusal::words`]). **Automation** is a program's work, marked on a thread by [`confine_automation`] and in the whole process by
//! [`confine_process`], except inside [`unconfined`]; a thread handed work carries the mark ([`ScopeHandle`]).

mod request;

mod access;
mod automation_roots;
mod network_path;
mod refusal;
mod restore;
mod scope_handle;

pub use scope_handle::ScopeHandle;

pub use automation_roots::{AutomationRoots, MOST_COMPONENTS, MOST_PATH_BYTES, MOST_ROOTS};

pub use refusal::Refusal;

pub use access::Access;

pub use request::{READ_ENV, READ_FLAG, RootRequest, WRITE_ENV, WRITE_FLAG};

use automation_roots::same_component_with;
use restore::Restore;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use network_path::{Prefix, network_or_device};

thread_local! {
    /// This thread's scope; `None`: the process's ([`confine_process`]).
    static SCOPE: RefCell<Option<Scope>> = const { RefCell::new(None) };
    /// The calls to the file system `resolve` has made on this thread (`probes_made`).
    static PROBES: Cell<u64> = const { Cell::new(0) };
}

/// Set for a process that is all automation: the roots in force in every thread outside [`confine_automation`] and [`unconfined`], if any.
static PROCESS: OnceLock<Option<Arc<AutomationRoots>>> = OnceLock::new();

/// One folder that is granted: the real folder, and its name as it was given, made absolute.
#[derive(Debug)]
struct Root {
    /// The folder made absolute with its links followed: what real paths are compared with.
    resolved: PathBuf,
    /// The folder as given, made absolute and not resolved: a path that cannot be resolved is told apart from one outside by comparing its name with this (and with `resolved`).
    given: PathBuf,
    /// `resolved` without Windows' `\\?\` prefix, for people.
    shown: String,
}

/// Whose work a thread does ([`confine_automation`], [`unconfined`]).
#[derive(Clone, Debug)]
enum Scope {
    /// A program's, with the roots that keep it, if any were given.
    Automation(Option<Arc<AutomationRoots>>),
    /// The person's.
    Unconfined,
}

impl Root {
    /// The folder at `path`, which must be there.
    fn open(path: &Path, access: Access) -> Result<Root, String> {
        let words = |why: &str| format!("cannot use the automation {} root `{}`: {why}", access.kind(), crate::shown(&path.to_string_lossy(), 200));
        let resolved = std::fs::canonicalize(path).map_err(|e| words(&e.to_string()))?;
        if !resolved.is_dir() {
            return Err(words("it is not a folder"));
        }
        let given = std::path::absolute(path).map_err(|e| words(&e.to_string()))?;
        let shown = plain(&resolved).to_string_lossy().into_owned();
        Ok(Root { resolved, given, shown })
    }

    /// Whether this root lies on `share`: its real path or its given path names the same server and share.
    fn lies_on(&self, share: Prefix<'_>) -> bool {
        [&self.resolved, &self.given].into_iter().any(|path| {
            let text = path.to_string_lossy();
            network_or_device(&text).is_some_and(|prefix| prefix.same_share(share))
        })
    }
}

/// Marks the whole process as automation, for good, with `roots` in force when they are given. `false` when it was marked already (it stays as it was).
pub fn confine_process(roots: Option<Arc<AutomationRoots>>) -> bool {
    PROCESS.set(roots).is_ok()
}

fn with_scope<T>(scope: Option<Scope>, f: impl FnOnce() -> T) -> T {
    let _restore = Restore(SCOPE.with(|s| s.replace(scope)));
    f()
}

/// Runs `f` as automation on this thread, with `roots` in force when they are given (`None`: the roots already in force, or none). A network or device path is refused then,
/// unless a root lies on that share.
pub fn confine_automation<T>(roots: Option<&Arc<AutomationRoots>>, f: impl FnOnce() -> T) -> T {
    with_scope(Some(Scope::Automation(roots.cloned().or_else(current))), f)
}

/// Runs `f` as the person's work, with no roots in force on this thread: what the person at the keyboard does, and the window's own work with the paths it holds (the stencils it opened).
pub fn unconfined<T>(f: impl FnOnce() -> T) -> T {
    with_scope(Some(Scope::Unconfined), f)
}

/// The roots in force on this thread, if any.
pub fn current() -> Option<Arc<AutomationRoots>> {
    SCOPE.with(|s| match &*s.borrow() {
        Some(Scope::Automation(roots)) => roots.clone(),
        Some(Scope::Unconfined) => None,
        None => PROCESS.get().cloned().flatten(),
    })
}

/// Whether this thread does a program's work.
fn is_automation() -> bool {
    SCOPE.with(|s| match &*s.borrow() {
        Some(Scope::Automation(_)) => true,
        Some(Scope::Unconfined) => false,
        None => PROCESS.get().is_some(),
    })
}

/// The path to use for `access` to `path`: the real path, inside a root, when roots are in force; `path` as it is when none are, unless
/// automation asks for a share or the device space, which is refused before the file system is asked.
pub fn allow(path: &Path, access: Access) -> Result<PathBuf, Refusal> {
    match current() {
        Some(roots) => roots.check(path, access),
        None => without_roots(path, access),
    }
}

/// The path to write the file at `path` by: [`allow`] with the file's name kept apart from the real path of its folder, so that **a link standing at the name is refused** and
/// never written through (see [`AutomationRoots::check_entry`]); `path` as it is when no roots are in force, except what [`allow`] refuses automation.
pub fn allow_entry(path: &Path, access: Access) -> Result<PathBuf, Refusal> {
    match current() {
        Some(roots) => roots.check_entry(path, access),
        None => without_roots(path, access),
    }
}

/// A path judged with no roots in force: automation is refused a network or device path, and any other path is passed on as it is.
fn without_roots(path: &Path, access: Access) -> Result<PathBuf, Refusal> {
    refuse_unreached(path, access)?;
    Ok(path.to_path_buf())
}

/// Refuses a network or device path that this thread's work may not reach, before any look at it: what [`allow`] does first, for a caller that looks at a path by
/// other means (a `canonicalize`) before it reads or writes it. Every other path passes, roots or not.
pub(crate) fn refuse_unreached(path: &Path, access: Access) -> Result<(), Refusal> {
    match current() {
        Some(roots) if barred(path, roots.of(access)) => Err(Refusal::Outside(access)),
        None if is_automation() && barred(path, &[]) => Err(Refusal::Network(access)),
        _ => Ok(()),
    }
}

/// Whether `path` is a network share or a device path that none of `roots` lies on.
fn barred(path: &Path, roots: &[Root]) -> bool {
    let text = path.to_string_lossy();
    network_or_device(&text).is_some_and(|prefix| !roots.iter().any(|r| r.lies_on(prefix)))
}

/// Looks at what `file` opened, when roots are in force: `checked` is the real path [`allow`] gave, and the file opened at it must be a file inside a root of the kind. A link put
/// in the path's place between the check and the open (or a folder on its way turned into a link) is [`Refusal::Swapped`]. With no roots in force it asks nothing.
pub fn verify_opened(file: &std::fs::File, checked: &Path, access: Access) -> Result<(), Refusal> {
    match current() {
        Some(roots) => roots.verify(file, checked, access),
        None => Ok(()),
    }
}

/// Whether `file`, which was opened, is the file standing at `checked`, by the identity the system gives a file (an error in asking is no). **A link standing at `checked` is
/// looked at as itself and never followed**: it is no regular file, and not the file it leads to.
#[cfg(unix)]
fn is_the_file_at(file: &std::fs::File, checked: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    // What `same_file::Handle` compares on Unix (the device and the inode), from a look at the path that does not follow a link at its end, and not a second open of it: a path
    // opened for reading follows a link and waits for a writer when a pipe was put in its place (`file.rs` opens without waiting for the same reason).
    matches!((file.metadata(), std::fs::symlink_metadata(checked)), (Ok(a), Ok(b)) if b.file_type().is_file() && a.dev() == b.dev() && a.ino() == b.ino())
}

/// [`is_the_file_at`] on Windows: the volume serial number and the file index, through `same_file::Handle`, of the file the path opens **as itself**.
#[cfg(windows)]
fn is_the_file_at(file: &std::fs::File, checked: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    // FILE_FLAG_BACKUP_SEMANTICS lets a folder be opened too (and refused below), and FILE_FLAG_OPEN_REPARSE_POINT opens a symbolic link or a junction standing at the path as
    // itself and does not follow it.
    const BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    let there = std::fs::OpenOptions::new().read(true).custom_flags(BACKUP_SEMANTICS | OPEN_REPARSE_POINT).open(checked);
    let Ok(there) = there else { return false };
    if !there.metadata().is_ok_and(|meta| meta.file_type().is_file()) {
        return false;
    }
    // `Handle::from_file` takes the file it is given, so the opened file gives a duplicate of its handle, which is the same open file. Both handles are held while they are
    // compared, as a file index is only stable while a handle to the file is open.
    let opened = file.try_clone().and_then(same_file::Handle::from_file);
    matches!((opened, same_file::Handle::from_file(there)), (Ok(a), Ok(b)) if a == b)
}

/// [`is_the_file_at`] where there is no identity to ask: no file is shown to be the one that was checked.
#[cfg(not(any(unix, windows)))]
fn is_the_file_at(_file: &std::fs::File, _checked: &Path) -> bool {
    false
}

/// The real path of the file a handle holds, as the kernel gives it (`/proc/self/fd`); `None` where `/proc` is not there.
#[cfg(target_os = "linux")]
fn linux_real_path(file: &std::fs::File) -> Option<PathBuf> {
    use std::os::fd::AsRawFd;
    std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()
}

/// Whether `path` (resolved) is `root` or inside it, part by part.
fn inside(path: &Path, root: &Path) -> bool {
    let mut path = path.components();
    root.components().all(|r| path.next().is_some_and(|p| same_component_with(p, r, cfg!(windows))))
}

/// `path` without Windows' `\\?\` prefix (which `canonicalize` adds), for people to read.
fn plain(path: &Path) -> PathBuf {
    if !cfg!(windows) {
        return path.to_path_buf();
    }
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => path.to_path_buf(),
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/file_access/seams.rs"]
pub mod seams;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/file_access/tests.rs"]
mod tests;
