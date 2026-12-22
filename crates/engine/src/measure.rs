//! The faces the engine's commits measure text in.
//!
//! A cell that calls `TEXTWIDTH` or `TEXTHEIGHT` (`TxtWidth`, `TxtHeight` of a master's text block) is worked out again when an edit changes what it
//! reads, and its number depends on the faces the text is laid out in. The renderer lays the same text out in the machine's faces, so a window shares
//! the renderer's font database with the commits it makes ([`set_measure_fonts`]), and every commit takes its options from `eval_options`. **Reading
//! the machine's faces never holds up a first frame**: the scan of the font folders (it stops at eight seconds) runs on a thread of its own
//! ([`start_system_fonts`], a [`SharedFonts`]), and only a commit that measures text, or an export, waits for it, so nothing measures in the bundled
//! faces once the window can show the machine's. With no database set (a library, a test) the commits measure in the bundled faces, the same on every
//! machine, and an export or a print builds the machine's faces for itself ([`renderer_fonts`]).

use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::thread::JoinHandle;

use diacraft_calc::{EvalOptions, Fonts};
use diacraft_fonts::FontDb;

static MEASURE_FONTS: RwLock<Option<SharedFonts>> = RwLock::new(None);

/// The faces text is set in: a database, or the scan on its thread that is finding it. A clone is another holder of the same faces, and every
/// holder that asks gets the same `Arc<FontDb>`.
#[derive(Clone)]
pub struct SharedFonts(Arc<Found>);

struct Found {
    /// The database, once there is one.
    ready: OnceLock<Arc<FontDb>>,
    /// The scan, until its answer is taken. It never ends in a panic: it catches its own.
    scan: Mutex<Option<JoinHandle<Arc<FontDb>>>>,
}

impl SharedFonts {
    /// A database in hand.
    pub fn ready(db: Arc<FontDb>) -> SharedFonts {
        let ready = OnceLock::new();
        let _ = ready.set(db);
        SharedFonts(Arc::new(Found { ready, scan: Mutex::new(None) }))
    }

    /// The faces. **Waits** for the scan if it is still going; call it on a thread that may wait (a worker, not the window's).
    pub fn get(&self) -> Arc<FontDb> {
        if let Some(db) = self.0.ready.get() {
            return Arc::clone(db);
        }
        // A holder that gets the lock after another has taken the answer finds it in `ready`.
        let mut scan = self.0.scan.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        self.take(&mut scan)
    }

    /// The faces if they are there, and `None` when the scan is still going. Never waits.
    pub fn try_get(&self) -> Option<Arc<FontDb>> {
        if let Some(db) = self.0.ready.get() {
            return Some(Arc::clone(db));
        }
        let mut scan = self.0.scan.try_lock().ok()?;
        if scan.as_ref().is_some_and(|handle| !handle.is_finished()) {
            return None;
        }
        Some(self.take(&mut scan))
    }

    /// How many holders there are (this one included).
    pub fn holders(&self) -> usize {
        Arc::strong_count(&self.0)
    }

    /// The answer of the scan, joined, or what is already there; `scan` is the lock on it.
    fn take(&self, scan: &mut Option<JoinHandle<Arc<FontDb>>>) -> Arc<FontDb> {
        if let Some(db) = self.0.ready.get() {
            return Arc::clone(db);
        }
        let db = match scan.take() {
            Some(handle) => handle.join().unwrap_or_else(|_| fallback()),
            None => fallback(),
        };
        Arc::clone(self.0.ready.get_or_init(|| db))
    }
}

impl std::fmt::Debug for SharedFonts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0.ready.get() {
            Some(db) => write!(f, "SharedFonts({} faces)", db.face_count()),
            None => write!(f, "SharedFonts(being read)"),
        }
    }
}

/// The faces to use when none can be read: the bundled ones, the same on every machine.
fn fallback() -> Arc<FontDb> {
    Arc::new(FontDb::bundled())
}

/// What a scan found, or the bundled faces and a warning when it panicked.
fn found(scan: impl FnOnce() -> FontDb) -> Arc<FontDb> {
    match crate::guard::catch_panic(scan) {
        Ok(db) => Arc::new(db),
        Err(why) => {
            log::warn!("reading the fonts of this machine failed ({}): the bundled faces are used", crate::shown(&why, 200));
            fallback()
        }
    }
}

/// What is shared now, if anything.
fn current() -> Option<SharedFonts> {
    // A lock a panic poisoned still holds a value that is a whole `Option`, so it is taken all the same.
    MEASURE_FONTS.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}

fn share(fonts: Option<SharedFonts>) {
    *MEASURE_FONTS.write().unwrap_or_else(std::sync::PoisonError::into_inner) = fonts;
}

/// Shares `fonts` with every commit of the engine from now on (`None` takes it back): the database the renderer draws text in.
///
/// **An application sets it once, at its start, before it runs a command**, with the one database its renderers, its previews and its prints
/// are given as well ([`start_system_fonts`] and [`use_system_fonts`] do this): a commit made before it is set measures in the bundled faces,
/// and two databases would measure text in faces the other does not draw it in. **It is a setting of the process**, because the commits are
/// made deep in the editing commands, which hold a document and not a window: tests that set it do not see each other's value under
/// `cargo nextest`, which runs each in a process of its own, and may under a plain `cargo test`, which runs them on threads of one.
pub fn set_measure_fonts(fonts: Option<Arc<FontDb>>) {
    share(fonts.map(SharedFonts::ready));
}

/// Starts reading the machine's faces and the bundled ones on a thread of its own, **at once and without waiting**, and shares what it finds
/// with every commit and every export of the engine; the application gives the same [`SharedFonts`] to what it draws with. For a window's
/// start, the first thing in `main`: the first frame never waits for the scan. If the thread cannot be had, or the scan panics, the bundled
/// faces are used and a warning is logged.
pub fn start_system_fonts() -> SharedFonts {
    scan_fonts_with(FontDb::system_and_bundled)
}

/// As [`start_system_fonts`], with `scan` for the work on the thread: for a test that holds the scan back, or has it fail.
pub fn scan_fonts_with(scan: impl FnOnce() -> FontDb + Send + 'static) -> SharedFonts {
    let spawned = std::thread::Builder::new().name("diacraft-fonts".into()).spawn(move || found(scan));
    let fonts = match spawned {
        Ok(handle) => SharedFonts(Arc::new(Found { ready: OnceLock::new(), scan: Mutex::new(Some(handle)) })),
        Err(e) => {
            log::warn!("no thread to read the fonts of this machine on ({e}): the bundled faces are used");
            SharedFonts::ready(fallback())
        }
    };
    share(Some(fonts.clone()));
    fonts
}

/// Reads the machine's faces and the bundled ones, **on this thread**, and shares the database as [`start_system_fonts`] does. For a command
/// line that has nothing to show before it has them, before its first command.
pub fn use_system_fonts() -> Arc<FontDb> {
    let fonts = found(FontDb::system_and_bundled);
    set_measure_fonts(Some(Arc::clone(&fonts)));
    fonts
}

/// The bundled faces alone, shared as [`use_system_fonts`] shares the machine's: nothing is read from the machine, so a run measures and draws
/// the same on every machine (`diacraft-cli --bundled-fonts`).
pub fn use_bundled_fonts() -> Arc<FontDb> {
    let fonts = fallback();
    set_measure_fonts(Some(Arc::clone(&fonts)));
    fonts
}

/// The database set by [`set_measure_fonts`] or the scan [`start_system_fonts`] began, if any. **Waits** for a scan that is still going.
pub fn measure_fonts() -> Option<Arc<FontDb>> {
    current().map(|fonts| fonts.get())
}

/// As [`measure_fonts`], but **never waits**: `None` when nothing is shared, and also while the scan is still going. For a read that runs in the
/// window's frame and has a database of its own to fall back on (`shape.formatting` naming the default face, `formatting/face.rs`).
pub fn measure_fonts_now() -> Option<Arc<FontDb>> {
    current().and_then(|fonts| fonts.try_get())
}

/// The options of an evaluation the engine makes to commit an edit: the defaults, with the faces text is measured in. The faces are asked for
/// when a text is measured, and not here: a commit that measures no text never waits for a scan that is still going.
pub(crate) fn eval_options() -> EvalOptions {
    let fonts = current().map(|shared| match shared.try_get() {
        Some(db) => Fonts::shared(db),
        None => Fonts::lazy(move || shared.get()),
    });
    EvalOptions { fonts, ..EvalOptions::default() }
}

/// The faces an export or a print lays its text out in: the shared database when an application set one (so that a page is set in the faces the
/// person sees, and the machine's folders are not read again; it waits for a scan that is still going), else the machine's and the bundled
/// faces, read for this one.
pub fn renderer_fonts() -> Arc<FontDb> {
    measure_fonts().unwrap_or_else(|| Arc::new(FontDb::system_and_bundled()))
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/engine/src/measure/probes.rs"]
mod probes;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/measure/tests.rs"]
mod tests;
