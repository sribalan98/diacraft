//! A lock on `recent.toml.lock`, held until it is dropped.

use std::fs;
use std::path::Path;
use std::time::Duration;

/// How many times the lock is tried for when a write runs, and how long between tries: a fifth of a second at most, since a write runs on the window's thread.
const LOCK_TRIES: u32 = 20;
const LOCK_WAIT: Duration = Duration::from_millis(10);

/// A lock on `recent.toml.lock`, held until it is dropped. Without one (the file cannot be made, the platform has no locks) the write goes on.
pub(super) struct Lock(Option<fs::File>);

impl Lock {
    pub(super) fn take(path: &Path) -> Result<Lock, String> {
        let Ok(file) = fs::OpenOptions::new().create(true).truncate(false).write(true).open(path) else { return Ok(Lock(None)) };
        for _ in 0..LOCK_TRIES {
            match file.try_lock() {
                Ok(()) => return Ok(Lock(Some(file))),
                Err(fs::TryLockError::WouldBlock) => std::thread::sleep(LOCK_WAIT),
                Err(fs::TryLockError::Error(_)) => return Ok(Lock(None)),
            }
        }
        Err("another DiaCraft window is changing the list of recent drawings; the change is written in a moment".to_owned())
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        if let Some(file) = &self.0 {
            // Closing the file lets go of the lock as well; this only says so first.
            let _ = file.unlock();
        }
    }
}
