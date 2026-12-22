//! The pages a session keeps read for the snap, and the counts of the work a thread does reading them.
//!
//! A snapped command (a release, an arrow key, a turn, a resize, a drop) **finds the read the window made, and does not make it again**: the window
//! makes the index and the targets off its own thread (`ui-egui` `snap_reader.rs`), and on a page of 10,000 shapes a read is 240 milliseconds on the
//! command's thread against 10 for the same move with no snap. [`PageReads`] keeps a [`SnapPage`] **for each page**, keyed by the document's revision
//! ([`crate::Session::revision`]), the page, and the document's Snap and Glue settings (which decide the targets a query reads): an edit moves the
//! revision, and so do undo and redo, a new document and an opened file, and the old read is dropped the next time it is asked for.
//! [`crate::Session::snap_page`] makes a read and keeps it, and a command looks with [`crate::Session::kept_snap_page`] and, **finding none (a cold
//! page), reads the page itself**: correct, and slower. The memory is charged ([`SnapPage::held_bytes`], [`MAX_KEPT_BYTES`]), and [`counts`] says
//! what the calling thread read, so that a test holds a command's work to a number and never to a time.

use std::cell::Cell;
use std::sync::{Arc, Mutex, MutexGuard};

use diacraft_doc::Document;

use super::{DEFAULT_ZOOM, Edges, Extras, Hovered, OwnFrame, Query, Rect, SnapPage, SnapSettings, Subject, Turn, Use, hover, snap_ext, snap_turn};

/// About the most bytes the kept reads of a session hold in all. A page of [`super::index::MAX_INDEXED`] shapes is about 19 MiB by
/// [`SnapPage::held_bytes`] (a page of 10,000 turned stock shapes, at the measured prices), so three of them fit and a drawing of several
/// big pages keeps the ones in use and none of the rest. The charge is an estimate counted by the number of entries, at prices **measured from the
/// process's resident memory** (the first prices were 2.4 times too low) and rounded up, not the allocator's figure. **"About"**: the sum is checked
/// when a read is kept and when one is found, and a read grows after it is kept (the window's reader makes the index and the targets then), so
/// between two asks the sum may pass the cap by what one page of [`super::index::MAX_INDEXED`] shapes comes to, and no more: the reader works on the
/// page being dragged, and one page is asked for at a time.
pub const MAX_KEPT_BYTES: usize = 64 * 1024 * 1024;

thread_local! {
    static COUNTS: Cell<Counts> = const { Cell::new(Counts { page_reads: 0, index_builds: 0, target_builds: 0, kept_found: 0, kept_missing: 0, drops: 0, room_reads: 0 }) };
}

/// What a thread has done reading pages for the snap since [`reset_counts`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Pages read (`SnapPage::read`: the guides and the grid).
    pub page_reads: usize,
    /// Indexes of a page's shapes built (the 10 to 20 microseconds a shape).
    pub index_builds: usize,
    /// Target sets built for the library (every line of every indexed shape, sorted).
    pub target_builds: usize,
    /// Times a command looked for the kept read of its page and found it, and times it found none and read the page itself.
    pub kept_found: usize,
    pub kept_missing: usize,
    /// Drops made on a copy of the document to find the shape a master's drop makes (`snap::drop_preview`: the window's ghost and the places it is pulled by, U49).
    pub drops: usize,
    /// Reads of a page's containers for the dynamic grid inside them (`snap/rooms.rs`): one for a page read that is asked, whatever the moves.
    pub room_reads: usize,
}

/// What a drag will ask of its page: which kind of query it makes. A subject with sides of its own turned off the page's axes (`framed`) is told the guides that lie along no axis
/// too, so its set of targets is not the one of a subject without.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The box of shapes that move (or of a shape dropped, or of a text box) is snapped.
    Box { framed: bool },
    /// A resize's edges.
    Edges { framed: bool },
    /// A point: a drawing tool's, or the end of a connector.
    Point(Use),
    /// A turn by the rotation handle.
    Turn,
}

/// One kept read.
struct Entry {
    page: u32,
    revision: u64,
    settings: SnapSettings,
    read: Arc<SnapPage>,
    /// The tick of the last time it was asked for, for the one used longest ago to go first.
    used: u64,
}

#[derive(Default)]
struct Kept {
    entries: Vec<Entry>,
    clock: u64,
}

/// The reads a session keeps: at most one for each page, and at most `cap` bytes of them by [`SnapPage::held_bytes`], the page used longest ago
/// dropped first. **A read taken while a command runs is never kept**: a command that fails puts the revision back, and the revision it reached on
/// the way may be reached again by another document.
pub struct PageReads {
    cap: usize,
    kept: Mutex<Kept>,
}

impl PageReads {
    /// A cache that holds at most `cap` bytes (the engine's is [`MAX_KEPT_BYTES`]; a test gives a small one to see what goes).
    fn with_cap(cap: usize) -> PageReads {
        PageReads { cap, kept: Mutex::new(Kept::default()) }
    }

    /// The lock, taken even when a thread panicked holding it: what it guards is a list of reads, each of which is whole or not there.
    fn lock(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The read of `page` kept for this revision and these settings. **A kept read for the page of another revision or settings is dropped here**: the page has one entry, and an
    /// edit has made the old one of no use.
    pub fn get(&self, revision: u64, page: u32, settings: &SnapSettings) -> Option<Arc<SnapPage>> {
        let mut kept = self.lock();
        let at = kept.entries.iter().position(|e| e.page == page)?;
        let current = kept.entries.get(at).is_some_and(|e| e.revision == revision && e.settings == *settings);
        if !current {
            kept.entries.swap_remove(at);
            return None;
        }
        kept.clock = kept.clock.saturating_add(1);
        let clock = kept.clock;
        let entry = kept.entries.get_mut(at)?;
        entry.used = clock;
        let read = Arc::clone(&entry.read);
        // The read may have grown since it was kept (the reader makes its index after the window has it): charged again, whoever is asked.
        trim(&mut kept, self.cap);
        Some(read)
    }

    /// Keeps `read` as the read of `page` for this revision and these settings, in place of the one the page had, and drops what is over the cap.
    pub fn keep(&self, revision: u64, page: u32, settings: SnapSettings, read: Arc<SnapPage>) {
        let mut kept = self.lock();
        kept.entries.retain(|e| e.page != page);
        kept.clock = kept.clock.saturating_add(1);
        let used = kept.clock;
        kept.entries.push(Entry { page, revision, settings, read, used });
        trim(&mut kept, self.cap);
    }

    /// What the kept reads hold, by [`SnapPage::held_bytes`].
    pub fn held_bytes(&self) -> usize {
        self.lock().entries.iter().map(|e| e.read.held_bytes()).sum()
    }

    /// How many pages have a kept read: at most one each.
    pub fn len(&self) -> usize {
        self.lock().entries.len()
    }

    /// Whether no page has a kept read.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Drops every kept read: a new or opened drawing does.
    pub fn clear(&self) {
        self.lock().entries.clear();
    }
}

impl Default for PageReads {
    fn default() -> PageReads {
        PageReads::with_cap(MAX_KEPT_BYTES)
    }
}

/// What the calling thread has read since [`reset_counts`].
pub fn counts() -> Counts {
    COUNTS.with(Cell::get)
}

/// Starts the calling thread's count again from nothing.
pub fn reset_counts() {
    COUNTS.with(|c| c.set(Counts::default()));
}

/// Changes the calling thread's count.
pub(crate) fn count(change: impl FnOnce(&mut Counts)) {
    COUNTS.with(|c| {
        let mut now = c.get();
        change(&mut now);
        c.set(now);
    });
}

/// Makes `page` ready for the queries of `kind` by the shapes `moving` (sorted, each once): **one query whose answer is thrown away**, at the origin
/// where a box of no size is near nothing. The library's index and the target set live on the shared [`SnapPage`] and are keyed as a query keys them
/// (the shapes that move, whether shapes are read, whether the subject has sides of its own), so the queries that come after, by a window's drag or
/// by the command that sends its release, find them made. It is the work of the window's reader thread (`ui-egui` `snap_reader.rs`), and of a test
/// that makes a page ready as the window does. A command that finds a read the reader is still working on waits for the reader's work (the index is
/// made once, whoever asks first), which is no longer than making it itself.
pub fn make_ready(doc: &Document, page: &SnapPage, settings: &SnapSettings, moving: &[u32], kind: Kind) {
    let at = Rect { x0: 0.0, y0: 0.0, x1: 0.0, y1: 0.0 };
    // Any frame that has a size and numbers: the targets are keyed by whether there is one, not by what it is.
    let frame = |framed: bool| framed.then_some(OwnFrame { centre: (0.0, 0.0), width: 1.0, height: 1.0, angle: 0.5 });
    match kind {
        Kind::Box { framed } => {
            let query = Query { subject: Subject::Box(at), using: Use::Place, moving, zoom: DEFAULT_ZOOM, own_points: &[] };
            snap_ext(doc, page, settings, &query, Extras { frame: frame(framed), ..Extras::default() });
        }
        Kind::Edges { framed } => {
            // A resize that moves one side, spelled out: leaving the side out is a build error, and not a query that asks of no side.
            let edges = Edges { left: false, bottom: false, right: true, top: false };
            let query = Query { subject: Subject::Edges(at, edges), using: Use::Place, moving, zoom: DEFAULT_ZOOM, own_points: &[] };
            snap_ext(doc, page, settings, &query, Extras { frame: frame(framed), ..Extras::default() });
        }
        Kind::Point(using) => {
            let query = Query { subject: Subject::Point((0.0, 0.0)), using, moving, zoom: DEFAULT_ZOOM, own_points: &[] };
            snap_ext(doc, page, settings, &query, Extras::default());
            // What the extension lines of the shapes under the pointer are looked for in, while their option is on.
            hover(doc, page, settings, Hovered::default(), (0.0, 0.0), DEFAULT_ZOOM, moving);
        }
        Kind::Turn => {
            snap_turn(doc, page, settings, moving, Turn { pivot: (0.0, 0.0), angle: 0.0, radius: 1.0, zoom: DEFAULT_ZOOM });
        }
    }
}

/// Drops the entry used longest ago until the sum is within `cap`. The entry used last goes only when it is over the cap alone.
fn trim(kept: &mut Kept, cap: usize) {
    let mut sizes: Vec<usize> = kept.entries.iter().map(|e| e.read.held_bytes()).collect();
    while sizes.iter().sum::<usize>() > cap {
        let Some(oldest) = kept.entries.iter().enumerate().min_by_key(|(_, e)| e.used).map(|(i, _)| i) else { break };
        kept.entries.swap_remove(oldest);
        sizes.swap_remove(oldest);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/reads/tests.rs"]
mod tests;
