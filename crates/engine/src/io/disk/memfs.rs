//! Files held in memory, for a build that has no file system: the browser (`docs/web-app.md` "Files in the browser"). The page puts what the person
//! chose here under a name of its own making, and takes what a command wrote out again to hand it over. **Every rule a command applies to a path
//! stays as it is**, and the commands know no difference.
//!
//! The store is used always on `wasm32`, and on another target only by a thread that asks ([`use_on_this_thread`]: the tests of the browser's flow).
//! It belongs to the thread that made it, so a test never meets another test's files. It holds at most [`MAX_ENTRIES`] entries and [`MAX_BYTES`]
//! bytes, counted in the memory the process holds ([`crate::memory`]), and an entry is read once (moved out: a drawing, a picture) or held (copied at
//! each read: a stencil), as [`Keep`] says. **Nothing here is a link, a folder or a device**: a path names one file, and a name that is not there is
//! a new file.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::file::{FileError, FileStamp, SaveError};
use crate::memory::Hold;

/// The most entries a store holds. A drawing, a few stencils, a picture and what a save, an export or a print has written and not yet handed over come to far fewer.
pub const MAX_ENTRIES: usize = 64;

/// The most bytes a store holds in all: what the person has chosen to open and what is waiting to be handed over. A file the engine would not read in any case (past the budget of a read) is
/// refused sooner, from its size ([`admit`]).
pub const MAX_BYTES: u64 = 768 << 20;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static STORE: RefCell<Store> = RefCell::new(Store::default());
}

/// How an entry is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// The first read takes the bytes out of the store (no copy) and the entry is gone.
    Once,
    /// Every read copies the bytes, and the entry stays until it is removed.
    Held,
}

/// Why a file was not put.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PutError {
    /// The store holds [`MAX_ENTRIES`] already.
    TooMany,
    /// The bytes would pass [`MAX_BYTES`] in all, or the memory for them could not be had.
    NoRoom,
}

struct Entry {
    bytes: Vec<u8>,
    keep: Keep,
}

#[derive(Default)]
struct Store {
    files: BTreeMap<PathBuf, Entry>,
    /// The bytes of every entry, counted in the process's memory as long as they are held.
    hold: Option<Hold>,
}

impl Store {
    fn bytes(&self) -> u64 {
        self.files.values().map(|e| e.bytes.len() as u64).fold(0, u64::saturating_add)
    }

    /// Tells the process's ledger what the store holds now.
    fn recount(&mut self) {
        let held = self.bytes();
        match &self.hold {
            Some(hold) => hold.set(held),
            // The store is the program's, not a session's: its bytes are counted in the process's budget whichever command put them.
            None => self.hold = Some(crate::memory::Budget::process().hold(held)),
        }
    }
}

/// Whether this thread's files are in memory: always on `wasm32`, and on another target only where [`use_on_this_thread`] said so.
pub fn active() -> bool {
    cfg!(target_arch = "wasm32") || ON.with(Cell::get)
}

/// Makes this thread's files live in memory (`true`) or on the disk (`false`, what every thread starts with): for the tests of a flow that runs on the desktop as it runs in the browser. It
/// changes nothing on `wasm32`, where files are always in memory. Turning it off empties the store, so one test's files never reach another's.
pub fn use_on_this_thread(on: bool) {
    ON.with(|cell| cell.set(on));
    if !on {
        clear();
    }
}

/// Puts `bytes` under `path`, which replaces what was there. Refused, with nothing changed, when the store would hold more than [`MAX_ENTRIES`] or [`MAX_BYTES`].
pub fn put(path: &Path, bytes: Vec<u8>, keep: Keep) -> Result<(), PutError> {
    STORE.with(|store| {
        let mut store = store.borrow_mut();
        let replaced = store.files.get(path).map(|e| e.bytes.len() as u64);
        if replaced.is_none() && store.files.len() >= MAX_ENTRIES {
            return Err(PutError::TooMany);
        }
        if bytes_after_put(store.bytes(), replaced.unwrap_or(0), bytes.len() as u64).is_none() {
            return Err(PutError::NoRoom);
        }
        store.files.insert(path.to_path_buf(), Entry { bytes, keep });
        store.recount();
        Ok(())
    })
}

/// The bytes the store holds once an entry of `replaced` bytes among the `held` gives way to one of `new` bytes (`replaced` 0 for a new name), or `None` past [`MAX_BYTES`]: [`put`]'s count.
pub(crate) fn bytes_after_put(held: u64, replaced: u64, new: u64) -> Option<u64> {
    let after = held.saturating_sub(replaced).saturating_add(new);
    (after <= MAX_BYTES).then_some(after)
}

/// Puts a copy of `bytes` under `path`: what a save writes (the engine keeps its own bytes as the file it saved). The copy is made with `try_reserve`, so a drawing that cannot be had twice is
/// [`PutError::NoRoom`] and not an abort.
pub fn put_copy(path: &Path, bytes: &[u8], keep: Keep) -> Result<(), PutError> {
    // Looked at before the copy is made: a copy that would not be kept is not made.
    if bytes.len() as u64 > MAX_BYTES {
        return Err(PutError::NoRoom);
    }
    let mut copy = Vec::new();
    copy.try_reserve_exact(bytes.len()).map_err(|_| PutError::NoRoom)?;
    copy.extend_from_slice(bytes);
    put(path, copy, keep)
}

/// Whether there is an entry under `path`.
pub fn contains(path: &Path) -> bool {
    STORE.with(|store| store.borrow().files.contains_key(path))
}

/// The size of the entry under `path`.
pub(super) fn len(path: &Path) -> Option<u64> {
    STORE.with(|store| store.borrow().files.get(path).map(|e| e.bytes.len() as u64))
}

/// Removes the entry under `path`, and gives back its bytes (`None` when there is none): what the page takes of a file a command wrote, to hand it over.
pub fn take(path: &Path) -> Option<Vec<u8>> {
    STORE.with(|store| {
        let mut store = store.borrow_mut();
        let entry = store.files.remove(path)?;
        store.recount();
        Some(entry.bytes)
    })
}

/// Removes the entry under `path`, if there is one.
pub fn remove(path: &Path) {
    drop(take(path));
}

/// Removes every entry.
pub fn clear() {
    STORE.with(|store| {
        let mut store = store.borrow_mut();
        store.files.clear();
        store.recount();
    });
}

/// How many entries the store holds.
pub fn entries() -> usize {
    STORE.with(|store| store.borrow().files.len())
}

/// How many bytes the store holds in all.
pub fn bytes_held() -> u64 {
    STORE.with(|store| store.borrow().bytes())
}

/// The stamp of the entry under `path`: its size and no modified time, so a file in memory is compared by its size alone.
pub(crate) fn stamp(path: &Path) -> Option<FileStamp> {
    len(path).map(FileStamp::sized)
}

/// What `read_file_stamped` does for an entry: the bytes at most `max_bytes` long, and the stamp.
///
/// A name that is not there is [`FileError::NotFound`]; an entry past `max_bytes` is [`FileError::TooLarge`] and stays; a copy that cannot be had is [`FileError::OutOfMemory`] (an entry read
/// once is moved and needs none, so it is always had). A [`Keep::Once`] entry is gone after the read that has it.
pub(crate) fn read(path: &Path, max_bytes: u64) -> Result<(Vec<u8>, FileStamp), FileError> {
    STORE.with(|store| {
        let mut store = store.borrow_mut();
        let entry = store.files.get(path).ok_or(FileError::NotFound)?;
        let len = entry.bytes.len() as u64;
        if len > max_bytes {
            return Err(FileError::TooLarge { limit: max_bytes });
        }
        let stamp = FileStamp::sized(len);
        if entry.keep == Keep::Held {
            let mut copy = Vec::new();
            copy.try_reserve_exact(entry.bytes.len()).map_err(|_| FileError::OutOfMemory)?;
            copy.extend_from_slice(&entry.bytes);
            return Ok((copy, stamp));
        }
        let Some(moved) = store.files.remove(path) else { return Err(FileError::NotFound) };
        store.recount();
        Ok((moved.bytes, stamp))
    })
}

/// The first bytes, at most `most`, of the entry under `path`, which stays, whatever it is read as.
pub(crate) fn head(path: &Path, most: usize) -> Result<Vec<u8>, FileError> {
    STORE.with(|store| {
        let store = store.borrow();
        let entry = store.files.get(path).ok_or(FileError::NotFound)?;
        let part = entry.bytes.get(..entry.bytes.len().min(most)).unwrap_or(&entry.bytes);
        let mut copy = Vec::new();
        copy.try_reserve_exact(part.len()).map_err(|_| FileError::OutOfMemory)?;
        copy.extend_from_slice(part);
        Ok(copy)
    })
}

/// What `write_target` does for a file in memory: puts a copy of `bytes` under `target`, to be taken by whoever hands it over. A file that was held (a stencil's) is written as one read once: it is
/// what a command wrote, and not a file the person chose.
pub(crate) fn write(target: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    // A store with no room, whether for the bytes or for another name, has no room for the file.
    put_copy(target, bytes, Keep::Once).map_err(|_| SaveError::NoRoom)
}

/// Whether a file of `size` bytes may be put at all, judged as the engine judges a file it is asked to read: it must be under the cap a package file has, and **it must leave room for the read**
/// beside what the process holds ([`crate::memory::read_limits`]), or `file.open` would refuse it (`out_of_memory`, or `too_big` when the file alone is more than the whole budget). The page asks
/// this **before it reads a byte of the file**, because a browser that has to make room for a file the engine will not read has nothing to give back (its memory only grows).
pub fn admit(size: u64) -> Result<(), crate::OpenProblem> {
    let cap = crate::file::package_file_cap(&diacraft_vsdx::Limits::default());
    admitted(size, cap, || crate::memory::read_limits().max_memory, bytes_held)
}

/// [`admit`]'s rule, of a file of `size` bytes, the cap of a package file, the room a read has and the bytes the store holds (each of the last two asked only when the rule comes to it).
pub(crate) fn admitted(size: u64, cap: u64, room: impl FnOnce() -> u64, held: impl FnOnce() -> u64) -> Result<(), crate::OpenProblem> {
    if size > cap {
        return Err(crate::OpenProblem::FileTooLarge);
    }
    let room = room();
    // The read counts the file in its own budget, so a file that is all the room is no file it can read (`cmd::file::load_for_read` says the same).
    if size >= room {
        return Err(if size >= diacraft_vsdx::MAX_MEMORY { crate::OpenProblem::TooBig } else { crate::OpenProblem::OutOfMemory });
    }
    // The page holds the file once itself while it reads it and the store holds it until the engine takes it: both must fit beside the rest.
    if size.saturating_add(held()) > MAX_BYTES {
        return Err(crate::OpenProblem::OutOfMemory);
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/memfs/tests.rs"]
mod tests;
