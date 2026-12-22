//! The memory the engine holds beside the drawing an `.odg` save is given, **measured**, never priced by a ratio (`docs/commands/file.md`
//!). The writer's gate (`diacraft_odg::write`, `Limits::max_write_memory`) counts the model, the file read again, the package and what the
//! model has grown by; it cannot see what the engine holds beside them: the undo and redo steps, the pages the last save was given, the shapes it
//! flattened and the copies this save makes.
//!
//! **What is counted.** What a version of the drawing holds that nothing nearer holds: the chunks of shape lists, the shapes and the pages it reaches
//! that the drawing and the versions counted before it do not (the pointers are the identity, so a shared allocation is counted once), the parts of
//! the document's package, and the members of a group as the shapes of a page are. Each shape new to the walk is priced by what it holds (`shape_bytes`).
//! The walk looks at nothing that is shared, and stops as soon as the sum passes the memory a save may hold ([`held_beside`]).

mod sizer;
mod unshared;

pub(crate) use sizer::Sizer;

use std::collections::HashSet;
use std::mem::size_of;
use std::sync::Arc;
use unshared::Unshared;

use diacraft_doc::{Connect, Document, Page, Shape, ShapeList};

use crate::history::History;

/// The counts in front of what an `Arc` holds.
const ARC: u64 = 16;

/// What a parsed formula costs for each byte of its text: the tree is about 25 times the text (the reader's own measure).
const FORMULA_TREE: u64 = 25;

/// A chunk of a shape list: the allocation of up to [`diacraft_doc::CHUNK`] pointers, and its pointer in the list above it.
const CHUNK_BYTES: u64 = 16 + 8 * diacraft_doc::CHUNK as u64 + 8;

/// What a kept attribute or node costs besides its text: an allocation of its own.
const NODE_BYTES: u64 = 96;

/// What the walk has marked: the pages, the chunks and the shapes it has met, by their pointers, and the lists of connects it has priced.
#[derive(Default)]
struct Seen {
    pages: HashSet<usize>,
    chunks: HashSet<usize>,
    shapes: HashSet<usize>,
    part_chunks: HashSet<usize>,
    parts: HashSet<usize>,
    connects: Vec<diacraft_doc::Connects>,
}

/// The walk: what the versions hold that the ones before them do not.
struct Walk {
    seen: Seen,
    sizer: Sizer,
    /// The bytes found so far, and the most the walk goes on for (it stops, with the sum, past it).
    bytes: u64,
    stop: u64,
    /// The units the walk went through (shapes, chunks and pages looked at), for a test of what it costs.
    steps: u64,
}

impl Walk {
    fn over(&self) -> bool {
        self.bytes > self.stop
    }

    fn add(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_add(bytes);
    }

    /// Walks a list of shapes and what is in the groups in it, marking each chunk and shape on the way. With `price` unset nothing is priced (the drawing's own
    /// shapes are marked, not counted).
    fn list(&mut self, top: &ShapeList, price: bool) {
        let mut stack: Vec<&ShapeList> = vec![top];
        while let Some(list) = stack.pop() {
            if self.over() {
                return;
            }
            for chunk in list.chunk_arcs() {
                self.steps = self.steps.saturating_add(1);
                if !self.seen.chunks.insert(Arc::as_ptr(chunk) as usize) {
                    continue;
                }
                if price {
                    self.add(CHUNK_BYTES);
                }
                for shape in chunk.iter() {
                    self.steps = self.steps.saturating_add(1);
                    if !self.seen.shapes.insert(Arc::as_ptr(shape) as usize) {
                        continue;
                    }
                    if price {
                        let bytes = self.sizer.shape(shape);
                        self.add(bytes);
                    } else {
                        self.sizer.share_shape(shape);
                    }
                    if !shape.children.is_empty() {
                        stack.push(&shape.children);
                    }
                }
            }
        }
    }

    /// A page: its shapes and its connects, unless the page is one already walked.
    fn page(&mut self, page: &Arc<Page>, price: bool) {
        self.steps = self.steps.saturating_add(1);
        if !self.seen.pages.insert(Arc::as_ptr(page) as usize) {
            return;
        }
        if price {
            self.add(ARC + size_of::<Page>() as u64);
            if !page.connects.is_empty() && !self.seen.connects.iter().any(|c| c.shares_with(&page.connects)) {
                self.add((page.connects.len() as u64).saturating_mul(size_of::<Connect>() as u64 + NODE_BYTES));
                self.seen.connects.push(page.connects.clone());
            }
        } else if !page.connects.is_empty() {
            self.seen.connects.push(page.connects.clone());
        }
        self.list(&page.shapes, price);
    }

    /// The document's package parts: their chunks and items, the bytes of each buffer once.
    fn parts(&mut self, doc: &Document, price: bool) {
        for chunk in doc.parts.chunk_arcs() {
            self.steps = self.steps.saturating_add(1);
            if !self.seen.part_chunks.insert(Arc::as_ptr(chunk) as usize) {
                continue;
            }
            if price {
                self.add(CHUNK_BYTES);
            }
            for part in chunk.iter() {
                if self.over() {
                    return;
                }
                self.steps = self.steps.saturating_add(1);
                if !self.seen.parts.insert(Arc::as_ptr(part) as usize) {
                    continue;
                }
                if price {
                    let bytes = self.sizer.part(part);
                    self.add(bytes);
                } else {
                    self.sizer.share_part(part);
                }
            }
        }
    }

    fn document(&mut self, doc: &Document, price: bool) {
        self.parts(doc, price);
        if self.over() {
            return;
        }
        for page in doc.pages.iter() {
            self.page(page, price);
            if self.over() {
                return;
            }
        }
    }
}

/// What the engine holds beside what the save is given: **`given` is the drawing the writer is handed** (the copy, with the shapes flattened, or the model itself
/// when no shape needed it), whose shapes the writer's gate already counts, so the walk marks them and counts none of them. What is then priced is what the engine
/// holds that `given` does not: the `model` when it is not the drawing given (the shapes the copy replaced are still in it), the undo and redo steps of `history`,
/// the `saved` pages the writer's index holds and the `kept` shapes (the model's shapes the last save flattened). The sum, or the sum so far when it is past `stop`
/// (the walk ends there: it is already over). `steps` gets what the walk went through.
pub(crate) fn held_beside(
    given: &Document,
    model: &Arc<Document>,
    history: Option<&History>,
    saved: &[Arc<Page>],
    kept: &[Arc<Shape>],
    stop: u64,
    steps: &mut u64,
) -> u64 {
    let mut walk = Walk { seen: Seen::default(), sizer: Sizer::default(), bytes: 0, stop, steps: 0 };
    walk.document(given, false);
    if !std::ptr::eq(given, &**model) {
        walk.document(model, true);
    }
    if let Some(history) = history {
        for step in history.undo_documents().chain(history.redo_documents()) {
            if walk.over() {
                break;
            }
            if Arc::ptr_eq(step, model) {
                continue;
            }
            walk.document(step, true);
        }
    }
    if !walk.over() {
        for page in saved {
            walk.page(page, true);
        }
    }
    for shape in kept {
        if walk.over() {
            break;
        }
        walk.steps = walk.steps.saturating_add(1);
        if walk.seen.shapes.insert(Arc::as_ptr(shape) as usize) {
            let bytes = walk.sizer.shape(shape);
            walk.add(bytes);
            if !shape.children.is_empty() {
                walk.list(&shape.children, true);
            }
        }
    }
    *steps = walk.steps;
    walk.bytes
}

/// What a version of the drawing holds that the next version does not (the history's byte budget): the allocations the old version keeps alive
/// and the new one has let go of or replaced, priced as [`held_beside`] prices them (by what the shapes hold). A step of the history is charged this much:
/// the version it keeps is all that an edit of a few shapes of a drawing of thousands holds beside the drawing. The versions are compared as the edit made one
/// of the other: a page, a chunk of a list of shapes, a shape, behind the same pointer in both is shared and costs nothing, a shape that was replaced costs what it
/// holds (less the formulas the new one holds still), a shape that is gone costs what it and its members hold, and a list that changed length is paired by `ID`.
/// **What else is priced** (at the structural caps a page's sheet alone is 0.76 MB, which a `page.size` leaves behind in each step): the **page's
/// sheet** and the **document's sheet** when an edit replaced them (the cells they hold, and the sections the new sheet does not share), the **style list**, the
/// **masters**, the **themes** (their bytes), the colour and font tables, the title, the properties and the parts of the package (their bytes), each when a step
/// replaced or took it away. **Not priced:** the elements the model keeps as they were read, and the VSDX header: no command rewrites them.
/// **What it costs:** a look at the chunks of the lists the edit changed and at each shape in a chunk that is not shared, no more than the edit wrote; a list of
/// styles, masters or themes that was replaced is looked at whole once (65,536 pointers at the most). When the step let go of a picture or a part, the shapes of
/// the next version are walked once, until each of those buffers is found.
pub(crate) fn unshared_bytes(old: &Document, new: &Document) -> u64 {
    let mut diff = Unshared { sizer: Sizer::default(), bytes: 0 };
    diff.document(old, new);
    for page in old.pages.iter() {
        match new.pages.iter().find(|p| p.id == page.id) {
            Some(same) if Arc::ptr_eq(page, same) => {}
            Some(other) => diff.page(page, other),
            None => {
                let mut walk = Walk { seen: Seen::default(), sizer: std::mem::take(&mut diff.sizer), bytes: 0, stop: u64::MAX, steps: 0 };
                walk.page(page, true);
                diff.bytes = diff.bytes.saturating_add(walk.bytes);
                diff.sizer = walk.sizer;
            }
        }
    }
    diff.take_back(new);
    diff.bytes
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/hold/fixtures.rs"]
pub(crate) mod fixtures;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/hold/unshared_tests.rs"]
mod unshared_tests;
