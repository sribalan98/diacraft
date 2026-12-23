//! What is known of the documents lately judged: the figures of each, and the checks it is within.

use super::super::state::State;
use super::{LargestPage, Verdict};
use crate::file::OpenFile;
use diacraft_doc::Document;
use diacraft_sheetxml::model::SaveFigures;
use std::collections::VecDeque;
use std::sync::{Arc, Weak};

/// How many documents lately judged keep what is known of them, so that an edit after an undo walks only what it copied and stands on the check the drawing gone back to was within.
const KEPT: usize = 64;

/// What is known of the documents lately judged, and of those a save lately wrote or an open read.
#[derive(Debug, Default)]
pub(crate) struct Judgements {
    kept: VecDeque<(Weak<Document>, Verdict)>,
    /// The documents a save lately wrote or an open read, each with what that left of the pool of the model, so that an undo back past a save finds the open.
    proven: VecDeque<(Weak<Document>, u64)>,
    /// How many times an edit has made the pages of a drawing as a VSDX file has them: the tests count the work.
    pub(in crate::session) pages_made: u64,
}

/// A check, a save or an open that a drawing fits by, and how far the edits after it may take the drawing before the next check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Proof {
    /// The figures of the drawing it was made of.
    pub at: SaveFigures,
    /// What the charge of the figures may grow from there.
    pub step: u64,
    /// What the bytes of the blobs may grow from there.
    pub blobs: u64,
}

/// The proofs a drawing is within.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Standing {
    /// A proof with the margin kept: any edit within it stands.
    pub free: Option<Proof>,
    /// A proof that the drawing fits a save with no margin: an edit that does not make the drawing larger stands within it.
    pub fits: Option<Proof>,
}

impl Judgements {
    pub(super) fn known(&self, doc: &Arc<Document>) -> Option<Verdict> {
        self.kept.iter().rev().find(|(held, _)| is(held, doc)).map(|(_, verdict)| *verdict)
    }

    pub(crate) fn figures(&self, doc: &Arc<Document>) -> Option<SaveFigures> {
        self.known(doc).map(|verdict| verdict.figures)
    }

    /// What is known of the largest page of `doc`, when it was judged as the drawing of a VSDX file.
    pub(super) fn page(&self, doc: &Arc<Document>) -> Option<LargestPage> {
        self.known(doc).and_then(|verdict| verdict.page)
    }

    /// What the save or the open of `doc` left of the pool of the model, when `doc` is the one it wrote or read.
    pub(super) fn proved_room(&self, doc: &Arc<Document>) -> Option<u64> {
        self.proven.iter().rev().find(|(held, _)| is(held, doc)).map(|(_, room)| *room)
    }

    /// Keeps what an edit that was put in, which made `doc`, was judged to be.
    pub(crate) fn keep(&mut self, doc: &Arc<Document>, verdict: Verdict) {
        while self.kept.len() >= KEPT {
            self.kept.pop_front();
        }
        self.kept.push_back((Arc::downgrade(doc), verdict));
    }

    /// The open took `file`, which `doc` was read from, so the drawing fits: the edits after it are judged by what the open left of the pool of the model.
    pub(crate) fn took(&mut self, doc: &Arc<Document>, file: &OpenFile) {
        if let Some(native) = file.native() {
            while self.proven.len() >= KEPT {
                self.proven.pop_front();
            }
            self.proven.push_back((Arc::downgrade(doc), native.room()));
        }
    }

    /// A save has written the whole drawing of `state`, which was `written` before it recorded its time, so it fits, with what the write left of the pool to spare.
    pub(crate) fn saved(&mut self, written: &Arc<Document>, state: &State) {
        self.follow(written, &state.doc);
        if let Some(file) = state.source.as_ref()
            && Arc::ptr_eq(&state.doc, &state.clean)
        {
            self.took(&state.doc, file);
        }
    }

    /// The document that `carry` makes of `from`, which adds nothing a save is held to (the settings undo and redo leave alone): what was judged of `from` holds for it.
    pub(crate) fn carried(&mut self, from: Arc<Document>, carry: impl FnOnce(Arc<Document>) -> Arc<Document>) -> Arc<Document> {
        let to = carry(Arc::clone(&from));
        self.follow(&from, &to);
        to
    }

    /// Goes over to the document `to` that was made from `from` with nothing added (a View or Snap & Glue setting, or the time a save records).
    pub(crate) fn follow(&mut self, from: &Arc<Document>, to: &Arc<Document>) {
        if Arc::ptr_eq(from, to) {
            return;
        }
        if let Some(verdict) = self.known(from) {
            self.keep(to, verdict);
        }
        for (held, _) in self.proven.iter_mut().filter(|(held, _)| is(held, from)) {
            *held = Arc::downgrade(to);
        }
    }
}

fn is(held: &Weak<Document>, doc: &Arc<Document>) -> bool {
    std::ptr::eq(held.as_ptr(), Arc::as_ptr(doc))
}
