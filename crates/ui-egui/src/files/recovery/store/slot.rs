//! A recovery slot: the private folder of one drawing's snapshots, held by a file lock while it lives.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use super::checkpoint::Checkpoint;
use super::{
    ACTIVE, DRAWING, LOCK, LOCK_WAIT, MAX_DRAWING_BYTES, MAX_INFO_BYTES, PENDING_ACTIVE, PENDING_DRAWING, PENDING_INFO, PREFIX, RETIRED, Record,
    Snapshot, active, discard_locked, name_is_slot, records, remove_file, root_file, root_lock_within,
};

const MAX_SLOTS: usize = 32;
const MAX_TOTAL_BYTES: u64 = 160 * 1024 * 1024;

pub(in crate::files::recovery) struct Slot {
    root: PathBuf,
    path: PathBuf,
    live: File,
    /// How long a write waits for the store's lock: [`LOCK_WAIT`].
    wait: Duration,
}

impl Slot {
    pub fn create(root: &Path) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        private_dir(root, true)?;
        let guard = root_file(root)?;
        match guard.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(io::Error::from(io::ErrorKind::WouldBlock)),
            Err(TryLockError::Error(error)) => return Err(error),
        }
        let timestamp = jiff::Timestamp::now().as_millisecond();
        let process = std::process::id();
        for _ in 0..MAX_SLOTS {
            let seq = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = root.join(format!("{PREFIX}{timestamp}-{process}-{seq}"));
            match private_dir(&path, false) {
                Ok(()) => {
                    let live = OpenOptions::new().read(true).write(true).create_new(true).open(path.join(LOCK))?;
                    live.lock()?;
                    return Ok(Self { root: root.to_path_buf(), path, live, wait: LOCK_WAIT });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other("no recovery slot was available"))
    }

    /// Writes and validates sizes before publishing the new copy. The retirement marker
    /// makes a copy undiscoverable even if a save overlaps the final rename.
    pub fn write(&mut self, snapshot: &Snapshot, write_model: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
        let model = self.path.join(PENDING_DRAWING);
        let metadata = self.path.join(PENDING_INFO);
        let result = (|| {
            // Serialize staging across processes as well as publication. UI slot creation only tries this lock.
            let _guard = root_lock_within(&self.root, self.wait)?;
            remove_file(&model)?;
            write_model(&model)?;
            let size = fs::symlink_metadata(&model)?;
            if !size.is_file() || size.len() > MAX_DRAWING_BYTES || size.len() == 0 {
                return Err(io::Error::other("a recovery drawing exceeds the 64 MiB snapshot limit"));
            }
            if self.path.join(RETIRED).exists() {
                return Ok(());
            }
            let info = serde_json::to_vec(snapshot).map_err(io::Error::other)?;
            if info.len() > MAX_INFO_BYTES {
                return Err(io::Error::other("recovery metadata is too large"));
            }
            write_pending(&metadata, &info)?;
            prune(&self.root, &self.path, size.len())?;
            if !self.path.join(RETIRED).exists() {
                let old = active(&self.path)?;
                let next = old.map_or(Checkpoint::First, Checkpoint::alternate);
                let (drawing, info) = next.names();
                fs::rename(&model, self.path.join(drawing))?;
                fs::rename(&metadata, self.path.join(info))?;
                let active_marker = self.path.join(PENDING_ACTIVE);
                write_pending(&active_marker, &[next.byte()])?;
                fs::rename(&active_marker, self.path.join(ACTIVE))?;
                sync_folder(&self.path)?;
                if let Some(old) = old {
                    let (drawing, info) = old.names();
                    remove_file(&self.path.join(drawing))?;
                    remove_file(&self.path.join(info))?;
                }
            }
            Ok(())
        })();
        result.and(remove_file(&model)).and(remove_file(&metadata))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Marks a copy as obsolete before an intentional close can exit the process. A slot whose folder is gone (removed by hand, or by another window's
    /// clean-up) has nothing left to offer, so it counts as retired: an error here is kept and tried again on every frame.
    pub(crate) fn retire(path: &Path) -> io::Result<()> {
        let folder = match fs::symlink_metadata(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound && name_is_slot(path) => return Ok(()),
            other => other?,
        };
        if !name_is_slot(path) || !folder.is_dir() {
            return Err(io::Error::other("an invalid recovery slot"));
        }
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.join(RETIRED))
            .and_then(|file| file.sync_all())
            .or_else(|error| if error.kind() == io::ErrorKind::AlreadyExists { Ok(()) } else { Err(error) })?;
        // The marker's entry in the slot's folder is what a power loss would take away, and with it the retirement: it counts only once the folder is synced,
        // also when a retry finds the marker already there.
        sync_folder(path)
    }

    pub(crate) fn purge(self) -> io::Result<()> {
        let root = self.root.clone();
        let record = Record { info: None, drawing: self.path.join(DRAWING), bytes: 0, live: false };
        drop(self);
        discard(&root, &record)
    }

    /// `Slot::purge`, waiting for the store's lock for `bound` at most. The store's lock is taken before the slot's own is let go, so that no scan of another
    /// window can take the folder away in between.
    pub(crate) fn purge_within(self, bound: Duration) -> io::Result<()> {
        let _guard = root_lock_within(&self.root, bound)?;
        let root = self.root.clone();
        let record = Record { info: None, drawing: self.path.join(DRAWING), bytes: 0, live: false };
        drop(self);
        discard_locked(&root, &record)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        // Do not remove committed snapshots on an unclean shutdown.
        // The lifetime of this file lock identifies a live window to other processes.
        let _ = self.live.unlock();
    }
}

fn private_dir(path: &Path, recursive: bool) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(recursive);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(path)?;
    if !fs::symlink_metadata(path)?.is_dir() {
        return Err(io::Error::other("the recovery folder is not a private directory"));
    }
    Ok(())
}

/// Makes the entries of a folder durable, where a folder can be opened to be synced (Unix); nothing to do elsewhere.
fn sync_folder(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        File::open(path)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

fn write_pending(path: &Path, bytes: &[u8]) -> io::Result<()> {
    remove_file(path)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// Only a recovery slot known to the private root can be discarded. Other files are left untouched.
pub(in crate::files::recovery) fn discard(root: &Path, record: &Record) -> io::Result<()> {
    discard_within(root, record, LOCK_WAIT)
}

/// [`discard`], waiting for the store's lock for `bound` at most.
pub(in crate::files::recovery) fn discard_within(root: &Path, record: &Record, bound: Duration) -> io::Result<()> {
    let _guard = root_lock_within(root, bound)?;
    discard_locked(root, record)
}

fn prune(root: &Path, writing: &Path, bytes: u64) -> io::Result<()> {
    let mut copies = records(root, Some(writing), true, |path| fs::symlink_metadata(path))?;
    let mut total = copies.iter().fold(bytes, |total, record| total.saturating_add(record.bytes));
    // The copies of running windows stay whatever is done: when the new one would not fit beside them, no stale copy is taken away for it.
    let (running, running_bytes) = copies
        .iter()
        .filter(|record| record.live)
        .fold((0_usize, bytes), |(count, sum), record| (count.saturating_add(1), sum.saturating_add(record.bytes)));
    if running >= MAX_SLOTS || running_bytes > MAX_TOTAL_BYTES {
        return Err(io::Error::other("other windows are using the recovery storage limit"));
    }
    while copies.len() >= MAX_SLOTS || total > MAX_TOTAL_BYTES {
        let Some(index) = copies.iter().rposition(|record| !record.live) else {
            return Err(io::Error::other("other windows are using the recovery storage limit"));
        };
        let old = copies.remove(index);
        // Another process may have opened a slot since collecting the list. Never remove a live copy.
        if discard_locked(root, &old).is_ok() {
            total = total.saturating_sub(old.bytes);
        } else {
            return Err(io::Error::other("other windows are using the recovery storage limit"));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/files/recovery/store/slot/tests.rs"]
mod tests;
