//! Private, bounded recovery snapshots. Every live slot owns a native file lock.

mod checkpoint;
mod deadline;
mod slot;

use checkpoint::Checkpoint;
pub(super) use deadline::Deadline;
pub(super) use slot::{Slot, discard, discard_within};

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

const PREFIX: &str = "recovery-";
const LOCK: &str = "live.lock";
const INFO: &str = "drawing.json";
const DRAWING: &str = "drawing.diacraft";
const OTHER_INFO: &str = "drawing-next.json";
const OTHER_DRAWING: &str = "drawing-next.diacraft";
const ACTIVE: &str = "active";
const PENDING_ACTIVE: &str = "pending-active";
const PENDING_INFO: &str = "pending.json";
const PENDING_DRAWING: &str = "pending.diacraft";
const RETIRED: &str = "retired";
const MAX_ENTRIES: usize = 256;
const MAX_DRAWING_BYTES: u64 = diacraft_engine::recovery::MAX_BYTES;
const MAX_INFO_BYTES: usize = 16 * 1024;
/// The longest a scan, a write, a read or a removal waits for the store's lock. Another window holds it while it writes a copy, for a few seconds at most, and a window that is
/// stopped while it holds it must not keep this one waiting for ever. A wait that runs out is an error (`TimedOut`) and the work is tried again later.
pub(super) const LOCK_WAIT: Duration = Duration::from_secs(30);
const FILES: &[&str] = &[DRAWING, INFO, OTHER_DRAWING, OTHER_INFO, ACTIVE, PENDING_ACTIVE, PENDING_DRAWING, PENDING_INFO, RETIRED];

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Snapshot {
    pub title: String,
    pub original: Option<String>,
    pub saved: String,
}

#[derive(Clone, Debug)]
pub(super) struct Record {
    pub info: Option<Snapshot>,
    pub drawing: PathBuf,
    pub bytes: u64,
    live: bool,
}

/// Whether `path` is a file. A name that is not there is `false`; any other error is the answer, so that a copy whose files cannot be looked at now is not taken for
/// one that has none.
fn is_file(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(meta.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// The pair the slot's `active` marker names: `None` when there is no marker, or one that names no pair (a marker is read from disk, so it may hold anything). **A marker
/// that cannot be read is an error and no answer:** a disk error or too many open files says nothing about the copy, and the caller must leave the slot as it is.
fn active(path: &Path) -> io::Result<Option<Checkpoint>> {
    let path = path.join(ACTIVE);
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
        Ok(meta) if !meta.is_file() || meta.len() != 1 => return Ok(None),
        Ok(_) => {}
    }
    let mut byte = [0];
    match File::open(path).and_then(|mut file| file.read_exact(&mut byte)) {
        Ok(()) => Ok(Checkpoint::of_byte(byte[0])),
        // A marker cut short between the two looks names no pair either.
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(None),
        Err(error) => Err(error),
    }
}

/// The pair of the slot that has its files, if it has one. Like [`active`], an error is not "none": a file that cannot be looked at is not a file that is missing.
fn complete(path: &Path) -> io::Result<Option<Checkpoint>> {
    let Some(active) = active(path)? else { return Ok(None) };
    let has_file = |checkpoint: Checkpoint, metadata: bool| {
        let (drawing, info) = checkpoint.names();
        is_file(&path.join(if metadata { info } else { drawing }))
    };
    if has_file(active, false)? {
        Ok(Some(active))
    } else {
        // A storage device may have replayed an older directory entry after an interrupted flush.
        // Salvage the complete other pair rather than suppressing it or borrowing its metadata.
        let backup = active.alternate();
        Ok((has_file(backup, false)? && has_file(backup, true)?).then_some(backup))
    }
}

/// The store's lock, waited for for `bound` at most: no window waits without a limit for another that holds it. A lock that is still held when the time is out is the error
/// `TimedOut`.
fn root_lock_within(root: &Path, bound: Duration) -> io::Result<File> {
    let file = root_file(root)?;
    let until = Deadline::after(bound);
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => return Err(error),
        }
        if !until.pause() {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "the recovery folder is in use by another window"));
        }
    }
}

fn root_file(root: &Path) -> io::Result<File> {
    if !fs::symlink_metadata(root)?.is_dir() {
        return Err(io::Error::other("the recovery folder is not a private directory"));
    }
    let path = root.join("recovery.lock");
    if fs::symlink_metadata(&path).is_ok_and(|meta| !meta.is_file()) {
        return Err(io::Error::other("the recovery folder has an invalid lock"));
    }
    OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)
}

fn name_is_slot(path: &Path) -> bool {
    path.file_name().and_then(|name| name.to_str()).is_some_and(slot_name)
}

/// Whether `name`, a folder's name as the store lists it from disk, is a slot's: `recovery-` and then 1 to 80 digits and hyphens. Such a name holds no dot,
/// slash or other separator, so a slot can never name a folder outside the store's root.
fn slot_name(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|id| !id.is_empty() && id.len() <= 80 && id.bytes().all(|byte| byte.is_ascii_digit() || byte == b'-'))
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn slot_paths(root: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();
    for (count, entry) in entries.enumerate() {
        if count == MAX_ENTRIES {
            return Err(io::Error::other("the recovery folder has too many entries"));
        }
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() && name_is_slot(&path) {
            paths.push(path);
        }
    }
    Ok(paths)
}

fn stale_slot(path: &Path) -> io::Result<Option<File>> {
    let lock = path.join(LOCK);
    if !fs::symlink_metadata(&lock).is_ok_and(|meta| meta.is_file()) {
        return Ok(None);
    }
    let file = OpenOptions::new().read(true).write(true).open(lock)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

fn info(path: &Path) -> Option<Snapshot> {
    if !fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_INFO_BYTES as u64) {
        return None;
    }
    let mut file = File::open(path).ok()?.take(MAX_INFO_BYTES as u64 + 1);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    if bytes.len() > MAX_INFO_BYTES {
        return None;
    }
    let mut snapshot: Snapshot = serde_json::from_slice(&bytes).ok()?;
    snapshot.title = diacraft_engine::shown(&snapshot.title, 128);
    snapshot.original = snapshot.original.as_deref().map(|name| diacraft_engine::shown(name, 2048));
    snapshot.saved = snapshot.saved.parse::<jiff::Timestamp>().ok()?.to_string();
    Some(snapshot)
}

fn records(root: &Path, excluding: Option<&Path>, live: bool, lookup: impl Fn(&Path) -> io::Result<fs::Metadata>) -> io::Result<Vec<Record>> {
    let mut found = Vec::new();
    for path in slot_paths(root)? {
        if excluding == Some(path.as_path()) {
            continue;
        }
        let unlocked = match stale_slot(&path) {
            Ok(unlocked) => unlocked,
            Err(error) => {
                log::warn!("a recovery slot is unreadable: {error}");
                continue;
            }
        };
        if path.join(RETIRED).exists() {
            if let Some(lock) = unlocked {
                drop(lock);
                let record = Record { info: None, drawing: path.join(DRAWING), bytes: 0, live: false };
                // A previous process may have exited before it finished deleting the obsolete slot.
                let _ = discard_locked(root, &record);
            }
            continue;
        }
        if unlocked.is_none() && !live {
            continue;
        }
        let checkpoint = match complete(&path) {
            Ok(checkpoint) => checkpoint,
            Err(error) => {
                // What cannot be read now may be a good copy: it is left where it is, and offered when a later scan can read it.
                log::warn!("a recovery slot cannot be read and is left as it is: {error}");
                continue;
            }
        };
        let (drawing, metadata) = checkpoint.unwrap_or(Checkpoint::First).names();
        let drawing = path.join(drawing);
        let meta = match checkpoint.map(|_| lookup(&drawing)) {
            Some(Ok(meta)) if meta.is_file() => Some(meta),
            Some(Ok(_)) => {
                log::warn!("a recovery slot has no plain drawing and is left as it is");
                continue;
            }
            Some(Err(error)) => {
                // What cannot be looked at now may be a good copy: it is left where it is, and offered when a later scan can read it.
                log::warn!("a recovery slot cannot be read and is left as it is: {error}");
                continue;
            }
            None => None,
        };
        if let Some(meta) = meta {
            if let Some(checkpoint) = checkpoint.filter(|_| unlocked.is_some()) {
                let (stale_drawing, stale_info) = checkpoint.alternate().names();
                for name in [stale_drawing, stale_info, PENDING_DRAWING, PENDING_INFO, PENDING_ACTIVE] {
                    // This slot is not in use. A failed cleanup is retried when it is scanned again.
                    let _ = remove_file(&path.join(name));
                }
            }
            let info = if meta.len() <= MAX_DRAWING_BYTES { info(&path.join(metadata)) } else { None };
            found.push(Record { info, drawing, bytes: meta.len(), live: unlocked.is_none() });
        } else if let Some(lock) = unlocked {
            drop(lock);
            let record = Record { info: None, drawing, bytes: 0, live: false };
            // An unclean shutdown before publication must not leave unbounded staging files.
            let _ = discard_locked(root, &record);
        } else if !path.join(LOCK).exists() {
            // Slot creation also holds the root lock, so this cannot be a newly live slot.
            let _ = fs::remove_dir(&path);
        }
    }
    // IDs have timestamp prefixes and remain a stable fallback when metadata is damaged.
    found.sort_by(|a, b| {
        let time = |record: &Record| record.info.as_ref().and_then(|info| info.saved.parse::<jiff::Timestamp>().ok());
        time(b).cmp(&time(a)).then_with(|| b.drawing.cmp(&a.drawing))
    });
    Ok(found)
}

pub(super) fn list(root: &Path) -> io::Result<Vec<Record>> {
    list_within(root, LOCK_WAIT)
}

/// [`list`], waiting for the store's lock for `bound` at most.
fn list_within(root: &Path, bound: Duration) -> io::Result<Vec<Record>> {
    match fs::symlink_metadata(root) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other?,
    };
    let _guard = root_lock_within(root, bound)?;
    records(root, None, false, |path| fs::symlink_metadata(path))
}

/// Keep an old snapshot live until the recovered drawing is saved or intentionally replaced.
pub(super) fn lease(root: &Path, record: &Record) -> io::Result<File> {
    lease_within(root, record, LOCK_WAIT)
}

/// [`lease`], waiting for the store's lock for `bound` at most.
fn lease_within(root: &Path, record: &Record, bound: Duration) -> io::Result<File> {
    let _guard = root_lock_within(root, bound)?;
    let path = validated_path(root, record).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => io::Error::new(io::ErrorKind::NotFound, "the recovery copy no longer exists"),
        _ => error,
    })?;
    let lock = stale_slot(path)?.ok_or_else(|| io::Error::other("the recovery belongs to a running window"))?;
    let selected = complete(path)?.map(|selection| path.join(selection.names().0));
    if path.join(RETIRED).exists()
        || selected.as_ref() != Some(&record.drawing)
        || !fs::symlink_metadata(&record.drawing).is_ok_and(|meta| meta.is_file())
    {
        return Err(io::Error::other("the recovery copy no longer exists"));
    }
    Ok(lock)
}

fn discard_locked(root: &Path, record: &Record) -> io::Result<()> {
    let path = match validated_path(root, record) {
        Ok(path) => path,
        // A copy that is gone already (another window took it away) is as discarded as it can be.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let lock = stale_slot(path)?.ok_or_else(|| io::Error::other("the recovery belongs to a running window"))?;
    for name in FILES {
        remove_file(&path.join(name))?;
    }
    drop(lock);
    remove_file(&path.join(LOCK))?;
    fs::remove_dir(path)
}

/// The slot folder of `record`. A record that names no slot of the store is an invalid slot; a folder that is not there is the error `NotFound`, for the copy that has gone.
fn validated_path<'a>(root: &Path, record: &'a Record) -> io::Result<&'a Path> {
    let path = record.drawing.parent().ok_or_else(|| io::Error::other("an invalid recovery slot"))?;
    if !matches!(record.drawing.file_name().and_then(|name| name.to_str()), Some(DRAWING | OTHER_DRAWING))
        || path.parent() != Some(root)
        || !name_is_slot(path)
    {
        return Err(io::Error::other("an invalid recovery slot"));
    }
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => Ok(path),
        Ok(_) => Err(io::Error::other("an invalid recovery slot")),
        Err(error) => Err(error),
    }
}

/// Whether the copy of `record` is no longer on disk: its slot's folder was taken away.
pub(super) fn is_gone(record: &Record) -> bool {
    record.drawing.parent().is_some_and(|slot| matches!(fs::symlink_metadata(slot), Err(error) if error.kind() == io::ErrorKind::NotFound))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/store/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/files/recovery/store/kani_proofs.rs"]
mod kani_proofs;
