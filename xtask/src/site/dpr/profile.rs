//! A new folder for a browser's profile, removed when it is dropped.

use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, thread};

/// The most names tried for a profile folder before giving up: a random name of 128 bits is taken only by a folder that someone made on purpose.
const PROFILE_TRIES: usize = 16;

/// How many times, and how far apart, a profile folder is removed again when it is not removed the first time.
const REMOVE_TRIES: usize = 40;

const REMOVE_PAUSE: Duration = Duration::from_millis(250);

/// A new folder for a browser's profile, removed when it is dropped.
#[derive(Debug)]
pub(in crate::site) struct Profile(PathBuf);

impl Profile {
    pub(in crate::site) fn path(&self) -> &Path {
        &self.0
    }

    /// Makes a new folder under `base` with the names `next` gives, in turn: one that exists is skipped (it is someone's, not ours), and after [`PROFILE_TRIES`] of them it is an error. The folder is
    /// empty when this returns, so nothing in it, a `DevToolsActivePort` file included, is anything but what the browser started afterwards put there.
    pub(in crate::site) fn create_with(base: &Path, mut next: impl FnMut() -> String) -> Result<Profile, String> {
        for _ in 0..PROFILE_TRIES {
            let path = base.join(next());
            match create_private_dir(&path) {
                Ok(()) => {
                    let profile = Profile(path);
                    let empty = fs::read_dir(profile.path()).is_ok_and(|mut entries| entries.next().is_none());
                    return if empty {
                        Ok(profile)
                    } else {
                        Err(format!("{} is not empty, and a browser's profile must start so", profile.path().display()))
                    };
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("could not make {}: {e}", path.display())),
            }
        }
        Err(format!("could not make a profile folder of a name that was not taken under {} in {PROFILE_TRIES} tries", base.display()))
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        // Best effort: a folder that cannot be removed in all those tries is left, and it is private to this user (mode 0700 on Unix).
        let _ = remove_folder(&self.0, REMOVE_TRIES, REMOVE_PAUSE, |path| fs::remove_dir_all(path));
    }
}

/// Makes the folder `path`, which must not exist (its parent must): a folder that is already there, a link, or a file of that name is an error, never reused. On Unix its mode is 0700, so that no other
/// user can read or write what a browser keeps in it.
pub(in crate::site) fn create_private_dir(path: &Path) -> std::io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    // Not recursive: that would make the parents, and accept a folder that is there already.
    builder.recursive(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(path)
}

/// Removes `path` with `remove`, again after `pause` while it fails with anything but "not found", up to `tries` times, and gives the last failure. A browser that has just been stopped has processes of
/// its own (the renderers, the graphics process) that are still closing and still writing in its profile for a moment, and a removal that races with them fails or leaves the folder behind.
pub(in crate::site) fn remove_folder(
    path: &Path,
    tries: usize,
    pause: Duration,
    mut remove: impl FnMut(&Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let mut last = Ok(());
    for attempt in 0..tries {
        match remove(path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => last = Err(e),
        }
        if attempt + 1 < tries {
            thread::sleep(pause);
        }
    }
    last
}
