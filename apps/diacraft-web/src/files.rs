//! What the browser's file handling decides without touching the browser: which names a chooser offers, how a file is read in pieces, what a download is called and what type it is, and the
//! words a refused file is told in. It builds for every target, so the tests run it on the desktop; `files/web.rs` (on `wasm32` only) is the part that meets the browser and uses all of this.
//!
//! The rules of what a file may be (the budgets, the refusals) are the engine's: [`diacraft_engine::memfs::admit`] judges a file from its size **before a byte of it is read**, with the rule `file.open`
//! applies, so a file the engine would refuse is refused here at once and the page never makes room for it (a WebAssembly memory only grows).

#[cfg(target_arch = "wasm32")]
pub(crate) mod web;

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use diacraft_engine::OpenProblem;
use diacraft_engine::shown;
use diacraft_ui_egui::kinds::{
    DATA_FILE_EXTENSIONS, DATA_TEXT_EXTENSIONS, DATA_WORKBOOK_EXTENSIONS, DICTIONARY_EXTENSIONS_WEB, EMPLOYEE_TABLE_EXTENSIONS, OPEN_GROUPS,
    PICTURE_EXTENSIONS, STENCIL_EXTENSIONS,
};
use diacraft_ui_egui::{Want, refusal_text};

/// The size of the pieces a file is read in: a piece is copied from the browser's own memory into the page's, so the browser holds this much of a file twice at most, and the page can draw a frame
/// between two pieces.
pub const CHUNK_BYTES: u64 = 8 << 20;

/// The most handles to chosen files the page keeps for writing in place: a handle is small, and each is of a file the person chose.
pub const MAX_HANDLES: usize = 16;

/// The longest extension (with its dot) a browser's file chooser accepts in its list of types: a longer one makes the whole request fail.
const MAX_ACCEPT_EXTENSION: usize = 16;

/// The extensions `file.open` takes, as the desktop's Open dialog lists them: the groups of [`OPEN_GROUPS`], one after another (a test holds this to the engine's own list).
static DRAWING_EXTENSIONS: LazyLock<Vec<&'static str>> =
    LazyLock::new(|| OPEN_GROUPS.iter().flat_map(|(_, extensions)| extensions.iter().copied()).collect());

/// Which hand-over of each file is the newest. The window gives up on a save the browser does not answer, and the person saves again: the first may still be writing then, and must not end after
/// the second and leave the older drawing in the file. Each hand-over takes a turn, and one that has lost its turn does not finish its write.
#[derive(Debug, Default)]
pub struct Turns {
    last: u64,
    newest: Vec<(PathBuf, u64)>,
    /// The newest turn each file was given up on: at most [`MAX_HANDLES`] files, the one given up longest ago forgotten past that.
    given_up: Vec<(PathBuf, u64)>,
}

impl Turns {
    /// A turn for a hand-over of the file at `path`, which ends the turn of any before it. The file that was handed over longest ago is forgotten past [`MAX_HANDLES`].
    pub fn take(&mut self, path: &Path) -> u64 {
        self.last = self.last.wrapping_add(1);
        self.newest.retain(|(known, _)| known != path);
        self.newest.push((path.to_path_buf(), self.last));
        if self.newest.len() > MAX_HANDLES {
            self.newest.remove(0);
        }
        self.last
    }

    /// The window has given up on the hand-over of the file at `path`: its turn ends, as a later hand-over's would end it, and **a late answer of the browser (the permission, the open stream, a refusal)
    /// finds that it is no longer the newest and writes nothing**. The window holds one save of the drawing's file at a time (Save waits for the answer), so the newest hand-over of the path is the one
    /// it gave up on. The give-up is kept after the path's newest turn is forgotten, up to [`MAX_HANDLES`] files.
    pub fn give_up(&mut self, path: &Path) {
        let turn = self.take(path);
        self.given_up.retain(|(known, _)| known != path);
        self.given_up.push((path.to_path_buf(), turn));
        if self.given_up.len() > MAX_HANDLES {
            self.given_up.remove(0);
        }
    }

    /// Whether no later hand-over of the file at `path` has begun since `turn` was taken, and `turn` was not given up on. A file that is forgotten has had none that is known of, unless it was given up.
    pub fn holds(&self, path: &Path, turn: u64) -> bool {
        if self.given_up.iter().any(|(known, given_up)| known == path && turn <= *given_up) {
            return false;
        }
        self.newest.iter().find(|(known, _)| known == path).is_none_or(|(_, newest)| *newest == turn)
    }
}

/// The extensions a chooser for `want` lists first (every file can still be chosen: the engine says plainly if it is not what was wanted).
pub fn extensions(want: Want) -> &'static [&'static str] {
    match want {
        Want::Drawing => &DRAWING_EXTENSIONS,
        Want::Stencil => &STENCIL_EXTENSIONS,
        Want::Picture => &PICTURE_EXTENSIONS,
        Want::EmployeeTable => &EMPLOYEE_TABLE_EXTENSIONS,
        Want::DataWorkbook => &DATA_WORKBOOK_EXTENSIONS,
        Want::DataText => &DATA_TEXT_EXTENSIONS,
        Want::DataFile => &DATA_FILE_EXTENSIONS,
        Want::Dictionary => &DICTIONARY_EXTENSIONS_WEB,
    }
}

/// What the chooser for `want` is called.
pub fn description(want: Want) -> &'static str {
    match want {
        Want::Drawing => "Drawings, stencils and templates",
        Want::Stencil => "Stencils",
        Want::Picture => "Pictures",
        Want::EmployeeTable => "Employee tables",
        Want::DataWorkbook => "Excel workbooks",
        Want::DataText => "Text files",
        Want::DataFile => "Workbooks and text files",
        Want::Dictionary => "Dictionaries",
    }
}

/// The `accept` of a file input: the extensions with their dots, joined by commas.
pub fn input_accept(want: Want) -> String {
    extensions(want).iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(",")
}

/// The extensions with their dots that a chooser of the File System Access API may list: those it accepts (a longer one, as `.diacraft-template`, makes the whole call fail, so it is left out of the
/// list; the chooser still lets the person pick any file).
pub fn listable(extensions: &[&str]) -> Vec<String> {
    extensions.iter().map(|e| format!(".{e}")).filter(|e| e.len() <= MAX_ACCEPT_EXTENSION).collect()
}

/// The type a download of a file called `name` is given, by its extension. A drawing is a package or XML the browser has no use for: it is saved, never shown.
pub fn mime_of(name: &str) -> &'static str {
    match std::path::Path::new(name).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("excalidraw") => "application/vnd.excalidraw+json",
        Some("pdf") => "application/pdf",
        // A shape report written as CSV: the media type the standard registers.
        Some("csv") => "text/csv",
        // A web page DiaCraft wrote; the download attribute saves it, the browser never shows it in place of the app.
        Some("html" | "htm") => "text/html",
        Some("pptx") => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "application/octet-stream",
    }
}

/// Whether the file called `name`, `size` bytes long, is more than the reader its name tells takes, by its first bytes, `head`: as many as
/// [`diacraft_engine::import::probe_length`] says, which is none for a file that is not.
pub fn past_its_reader(name: &str, size: u64, head: &[u8]) -> bool {
    diacraft_engine::import::file_limit(name, head).is_some_and(|limit| size > limit)
}

/// The ranges of a file of `size` bytes, a piece each, in order: `(start, end)` with `end` past the last byte, none empty, together all of the file and no byte twice.
pub fn chunks(size: u64) -> impl Iterator<Item = (u64, u64)> {
    let mut start = 0u64;
    std::iter::from_fn(move || {
        if start >= size {
            return None;
        }
        let end = start.saturating_add(CHUNK_BYTES).min(size);
        let piece = (start, end);
        start = end;
        Some(piece)
    })
}

/// The size of a file in bytes, from the number the browser gives (`File.size`, a double): `None` for what no file has (a negative number, a fraction, not a number, more than a page's memory
/// could be indexed with).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the checks above make the value a whole number from 0 below 2^32")]
pub fn size_of(reported: f64) -> Option<u64> {
    // 2^32 bytes is the most a WebAssembly memory holds, and the most `usize` is on that target.
    if reported.is_finite() && reported >= 0.0 && reported.fract() == 0.0 && reported < 4_294_967_296.0 {
        // The checks above make the cast exact.
        Some(reported as u64)
    } else {
        None
    }
}

/// How a file is called in a message: no folder, escaped, cut short.
pub fn name_in_words(name: &str) -> String {
    shown(name, 64)
}

/// What a person is told of a file that was refused from its size or for want of room: the desktop's words for the kind of trouble, with the file's name.
pub fn refused(name: &str, problem: OpenProblem) -> String {
    refusal_text(&name_in_words(name), problem)
}

/// What a person is told of a file the browser would not give: it could not be read (it was taken away, or changed while it was read).
pub fn unreadable(name: &str) -> String {
    format!("{} could not be read from your computer. It may have been moved, renamed or changed while it was being read.", name_in_words(name))
}

/// What a person is told of a file the page has no room to hold.
pub fn no_room(name: &str) -> String {
    format!("There is not enough memory to open {} in the browser. Close other tabs, or open a smaller file.", name_in_words(name))
}

/// What a person is told when the browser would not show its chooser (`why` is the browser's own words, escaped and cut short).
pub fn no_chooser(why: &str) -> String {
    format!("The browser would not show its file chooser: {}", shown(why, 160))
}

/// The name a download is saved under: the file's name in the engine's memory, which is the name the person gave it.
pub fn download_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(|| "drawing".to_owned(), |n| n.to_string_lossy().into_owned())
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-web/src/files/tests.rs"]
mod tests;
