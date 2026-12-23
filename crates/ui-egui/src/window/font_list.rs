//! The font families the Font box lists: the machine's, found on a thread of their own.
//!
//! Scanning the machine's font folders reads thousands of files on a crowded machine, so it never runs on the window's thread (gap U8 tells
//! the same story for the page's pictures): the first time the box is opened the scan starts, the box says "Loading fonts" until the list
//! arrives, and the window asks for a frame when it does. On the web there are no folders to read, so the list is the bundled faces and is
//! made on the spot. Tests give the scan a list of their own (`FontList::with_scan`).

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// The most families the box keeps: a machine with more than this has more than a person scrolls.
const MAX_FAMILIES: usize = 10_000;

/// The families of the machine, once they are known.
pub(crate) struct FontList {
    scan: Scan,
    families: Option<Arc<Vec<String>>>,
    waiting: Option<Receiver<Vec<String>>>,
    started: bool,
}

/// What finds the families: runs on the scan's thread.
pub type Scan = Arc<dyn Fn() -> Vec<String> + Send + Sync>;

impl FontList {
    /// A list that is found by `scan`.
    pub(crate) fn with_scan(scan: Scan) -> FontList {
        FontList { scan, ..FontList::default() }
    }

    /// Starts the scan if it has not been started: on a thread, and at once where there are none (the web).
    pub fn start(&mut self, ctx: &egui::Context) {
        if self.started {
            return;
        }
        self.started = true;
        let scan = Arc::clone(&self.scan);
        if cfg!(target_arch = "wasm32") {
            self.families = Some(Arc::new(tidy(scan())));
            return;
        }
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-fonts".into()).spawn(move || {
            // A scan that panics is a list with nothing in it: the box then offers only the face the shape has.
            let found = diacraft_engine::guard::catch_panic(|| scan()).unwrap_or_default();
            // A send that fails means the window is gone (the list was dropped with it): there is nobody to tell.
            let _ = tx.send(found);
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.waiting = Some(rx),
            Err(_) => self.families = Some(Arc::new(Vec::new())),
        }
    }

    /// Takes the answer of the scan if it has come. → whether the scan is still going.
    pub fn poll(&mut self, ctx: &egui::Context) -> bool {
        let Some(rx) = &self.waiting else { return false };
        match rx.try_recv() {
            Ok(found) => {
                self.families = Some(Arc::new(tidy(found)));
                self.waiting = None;
                ctx.request_repaint();
                false
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                true
            }
            Err(TryRecvError::Disconnected) => {
                self.families = Some(Arc::new(Vec::new()));
                self.waiting = None;
                false
            }
        }
    }

    /// The families, once the scan has answered.
    pub fn families(&self) -> Option<Arc<Vec<String>>> {
        self.families.clone()
    }
}

impl Default for FontList {
    fn default() -> Self {
        FontList { scan: system_scan(), families: None, waiting: None, started: false }
    }
}

/// The scan that reads the machine's fonts and the bundled ones.
fn system_scan() -> Scan {
    Arc::new(|| {
        if cfg!(target_arch = "wasm32") {
            diacraft_fonts::FontDb::bundled().families()
        } else {
            diacraft_fonts::FontDb::system_and_bundled().families()
        }
    })
}

/// The scan that lists the families of the faces the application found once and shares (`DiacraftApp::with_fonts`): no folder is read again.
/// It runs on the Font box's own thread, which waits there for the faces if they are still being read.
pub(crate) fn shared_scan(fonts: diacraft_engine::measure::SharedFonts) -> Scan {
    Arc::new(move || fonts.get().families())
}

/// The list as the box shows it: sorted without regard to case, each name once, no blank names and no more than [`MAX_FAMILIES`].
///
/// A name that begins with a full stop is not listed: macOS keeps those for its own interface (`.Aqua Kana`, `.SF NS`) and shows them in no font
/// menu, and on a Mac they came first in the box, above every font a person would pick. A drawing that names one still draws with it.
fn tidy(mut found: Vec<String>) -> Vec<String> {
    found.retain(|name| !name.trim().is_empty() && !name.starts_with('.'));
    found.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
    found.dedup();
    found.truncate(MAX_FAMILIES);
    found
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/font_list/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/font_list/seams.rs"]
mod seams;
