//! A lock on a file, held until it is dropped.

use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::files::PrefsError;

/// How many times a lock is tried for, and how long between tries: ten seconds at most. A change holds it for a read and an atomic write (a flush to the disk), which a loaded
/// machine can make slow; giving up early would lose the other program's word or this one's.
const LOCK_TRIES: u32 = 1_000;
const LOCK_WAIT: Duration = Duration::from_millis(10);

/// A lock on a file, held until it is dropped. Without one (the file cannot be made, the platform has no locks) the change goes on; a lock that another program holds for
/// ten seconds is an error, and nothing is changed.
pub(super) struct Lock(Option<fs::File>);

impl Lock {
    pub(super) fn take(path: &Path) -> Result<Lock, PrefsError> {
        let Ok(file) = fs::OpenOptions::new().create(true).truncate(false).write(true).open(path) else { return Ok(Lock(None)) };
        for _ in 0..LOCK_TRIES {
            match file.try_lock() {
                Ok(()) => return Ok(Lock(Some(file))),
                Err(fs::TryLockError::WouldBlock) => std::thread::sleep(LOCK_WAIT),
                Err(fs::TryLockError::Error(_)) => return Ok(Lock(None)),
            }
        }
        Err(PrefsError::Io("another program has been changing DiaCraft's word lists for ten seconds; try again in a moment".to_owned()))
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
