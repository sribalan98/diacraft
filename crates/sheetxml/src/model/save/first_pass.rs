//! The first pass of a save: every part made and measured, the blobs numbered and the document part whole.

use diacraft_container::Limits;
use diacraft_container::par::Lane;
use diacraft_container::xml::El;

use super::super::cost::TREE_ITEM_BYTES;
use super::super::encode::{EncState, Encoder, NoSink};
use super::super::stream::{ByteSink, ChildCap};
use super::{
    BlobSink, BlobSource, CodecError, Document, Made, RunCaps, SaveThreads, check_package, check_part, child_items_for, deepest_read, expected_bytes,
    items_within, limit,
};

/// What a save is made of, for the parts it makes in the first pass, and for the second to make them again.
#[derive(Clone, Copy)]
pub(super) struct FirstPass<'d> {
    pub(super) doc: &'d Document,
    pub(super) caps: (u64, u64),
    pub(super) part_error: (&'static str, u64),
    /// What one child of a page or master part may have.
    pub(super) child: ChildCap,
    /// The levels of nested elements a part may have.
    pub(super) levels: usize,
}

/// What the first pass of a save leaves for the second.
pub(super) struct FirstLeft<'d> {
    pub(super) pass: FirstPass<'d>,
    /// The document part, whole.
    pub(super) document: El,
    /// The blobs the first pass numbered.
    pub(super) state: EncState,
    pub(super) kept: HeldParts,
}

/// The bytes of the parts the first pass holds for the second, by place (the pages and then the masters): `None` for a part it let go.
type HeldParts = Vec<Option<Vec<u8>>>;

impl FirstPass<'_> {
    /// Part `at` of `doc` (the pages and then the masters) made as a stream by `enc` into a sink of `cap` bytes.
    pub(super) fn make(&self, enc: &mut Encoder<'_>, at: usize, cap: u64, child: ChildCap) -> Made {
        let mut sink = ByteSink::new(cap, self.part_error).with_levels(self.levels);
        let items = match self.doc.pages.get(at) {
            Some(page) => enc.page_stream(page, Some(child), &mut sink)?,
            None => match self.doc.masters.get(at - self.doc.pages.len()) {
                Some(master) => enc.master_stream(master, Some(child), &mut sink)?,
                None => return Err(CodecError::malformed("document", "a part the save has no model for")),
            },
        };
        Ok((items, sink.finish()))
    }

    /// The same, as a task that makes it with an encoder of its own: **it meets no blob it could number** (the numbers are given in the order the parts use them, and a part made out of order
    /// cannot know them), and a part that does, or passes a cap that is the task's share, is an `Err` that the caller makes again in its place.
    pub(super) fn alone(&self, at: usize, cap: u64, child: ChildCap) -> Made {
        let mut none = NoSink;
        let mut enc = Encoder::new(&mut none);
        enc.set_cap(self.caps.0, "XML items in one part", self.caps.0);
        enc.set_byte_cap(self.caps.1, self.part_error.0, self.part_error.1);
        self.make(&mut enc, at, cap, child)
    }

    /// Every page and master made and measured, in order, by `enc` or on the threads that `par` allows: the parts held for the second pass, and the bytes of every part
    /// together. The items of the parts add to `items`, those of the document part, to no more than `most`.
    fn make_all(&self, enc: &mut Encoder<'_>, par: SaveThreads, most: u64, items: u64) -> Result<(HeldParts, u64), CodecError> {
        let first = *self;
        let (doc, child, part_bytes) = (self.doc, self.child, self.caps.1);
        let over = |total: u64| items_within(total, most);
        let (mut total, mut bytes) = (items, 0u64);
        over(total)?;
        let parts = doc.pages.len().saturating_add(doc.masters.len());
        let mut kept: HeldParts = Vec::new();
        kept.try_reserve_exact(parts).map_err(|_| limit("parts in the drawing", u64::MAX))?;
        let mut kept_bytes = 0u64;
        // One part of the first pass taken into the totals: counted in the order of the single-threaded pass (the items, then the bytes), and held for the second pass when it fits.
        let mut take = |made: Made, kept: &mut HeldParts| -> Result<(), CodecError> {
            let (items, finished) = made?;
            total = total.saturating_add(items);
            over(total)?;
            let part = finished?;
            let len = u64::try_from(part.len()).unwrap_or(u64::MAX);
            bytes = bytes.saturating_add(len);
            if kept_bytes.saturating_add(len) <= par.keep / 2 {
                kept_bytes += len;
                kept.push(Some(part));
            } else {
                kept.push(None);
            }
            Ok(())
        };
        let window = usize::try_from(par.keep / 2).unwrap_or(usize::MAX);
        let together = par.threads > 1 && window > 0 && parts > 1;
        if together {
            // The share of a child's tree that a part made beside others has: the trees of the parts in flight are together what one tree is.
            let share = ChildCap { items: (child.items / u64::try_from(par.threads.min(parts)).unwrap_or(1)).max(1), ..child };
            let expected = |at: usize| -> usize {
                let shapes =
                    doc.pages.get(at).map(|p| p.shapes.len()).or_else(|| doc.masters.get(at - doc.pages.len()).map(|m| m.shapes.len())).unwrap_or(0);
                usize::try_from(expected_bytes(shapes)).unwrap_or(usize::MAX)
            };
            let speculative = |at: usize| expected(at) <= window;
            diacraft_container::par::lane(par.threads, |lane: &Lane<'_, '_, Made>| -> Result<(), CodecError> {
                // The part `next` is the next one to take into the totals: its result from the lane if it was given to a thread, and made here otherwise.
                let mut next = 0usize;
                let mut commit = |lane: &Lane<'_, '_, Made>, at: usize| -> Result<(), CodecError> {
                    let made = match speculative(at).then(|| lane.take()).flatten() {
                        // A part that fits its share, meets no blob and is not refused is the single-threaded part; any other is made as a single thread makes it, here and now.
                        Some(Ok(done @ Ok((_, Ok(_))))) => done,
                        _ => first.make(enc, at, part_bytes, child),
                    };
                    take(made, &mut kept)
                };
                for at in 0..parts {
                    if speculative(at) {
                        let charge = expected(at);
                        while lane.pending() > 0 && lane.charged().saturating_add(charge) > window {
                            commit(lane, next)?;
                            next += 1;
                        }
                        let cap = u64::try_from(charge).unwrap_or(u64::MAX).min(part_bytes);
                        lane.submit(charge, move || first.alone(at, cap, share));
                    }
                }
                while next < parts {
                    commit(lane, next)?;
                    next += 1;
                }
                Ok(())
            })?;
        } else {
            for at in 0..parts {
                take(first.make(enc, at, part_bytes, child), &mut kept)?;
            }
        }
        Ok((kept, bytes))
    }
}

/// The first pass of a save of `doc`, which holds `held` bytes of model: every page and master is made as a stream of its children, measured and let go (or held,
/// as `par` allows); the blobs they use are numbered; then the document part is whole, and the package the parts make is checked.
pub(super) fn first_pass<'d, B: BlobSink + BlobSource>(
    doc: &'d Document,
    blobs: &mut B,
    limits: &Limits,
    held: u64,
    run: &RunCaps,
    par: SaveThreads,
) -> Result<FirstLeft<'d>, CodecError> {
    let mut enc = Encoder::new(blobs);
    enc.check_document(doc)?;
    // The document part is a tree, held to what the reader takes in one.
    enc.set_cap(run.document_items, "XML items in one part", run.document_items);
    enc.set_byte_cap(run.part_bytes, run.part_error.0, run.part_error.1);
    let (mut document, doc_items) = enc.document_part(doc)?;
    let doc_bytes = enc.part_bytes();
    // A child has the room that is left beside the model and the document part's tree, which is held while the pages and masters are made.
    let child_items = child_items_for(limits, held.saturating_add(doc_items.saturating_mul(TREE_ITEM_BYTES))).min(run.child_items);
    // A part, however it is made, is at most the items the format allows (6.1): a page the reader opens as a stream of children is not a file that may pass it.
    let child = ChildCap { items: child_items, what: "XML items in one element of a part", max: child_items, part: run.part_items };
    let levels = deepest_read(&run.package);
    let pass = FirstPass { doc, caps: (run.document_items, run.part_bytes), part_error: run.part_error, child, levels };
    let (kept, mut bytes) = pass.make_all(&mut enc, par, run.items, doc_items)?;
    enc.add_blob_list(&mut document, doc_items, doc_bytes)?;
    enc.finish_document(&mut document, doc)?;
    bytes = bytes.saturating_add(check_part(&document, &run.package)?);
    let sizes: Vec<u64> = enc.records().iter().map(|r| r.size).collect();
    let count = 1usize.saturating_add(doc.pages.len()).saturating_add(doc.masters.len());
    check_package(bytes, count, sizes.iter().copied(), sizes.len(), &run.package)?;
    Ok(FirstLeft { pass, document, state: enc.into_state(), kept })
}
