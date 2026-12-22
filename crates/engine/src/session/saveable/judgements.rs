//! The figures of the documents lately judged, and the check the last of them is within.

use super::Verdict;
use diacraft_doc::Document;
use diacraft_sheetxml::model::SaveFigures;
use std::collections::VecDeque;
use std::sync::{Arc, Weak};

/// How many documents lately judged keep their figures, so that an edit after an undo walks only what it copied.
const KEPT: usize = 64;

/// The figures of the documents lately judged, and the check the last of them is within.
#[derive(Debug, Default)]
pub(crate) struct Judgements {
    kept: VecDeque<(Weak<Document>, SaveFigures)>,
    pub(super) checked: Option<(Weak<Document>, SaveFigures)>,
}

impl Judgements {
    pub(crate) fn figures(&self, doc: &Arc<Document>) -> Option<SaveFigures> {
        self.kept.iter().rev().find(|(held, _)| is(held, doc)).map(|(_, figures)| *figures)
    }

    pub(super) fn checked(&self, doc: &Arc<Document>) -> Option<SaveFigures> {
        self.checked.as_ref().filter(|(held, _)| is(held, doc)).map(|(_, figures)| *figures)
    }

    /// Keeps what an edit that was put in, which made `doc`, was judged to be.
    pub(crate) fn keep(&mut self, doc: &Arc<Document>, verdict: Verdict) {
        self.put(doc, verdict.figures);
        self.checked = verdict.checked.map(|figures| (Arc::downgrade(doc), figures));
    }

    fn put(&mut self, doc: &Arc<Document>, figures: SaveFigures) {
        while self.kept.len() >= KEPT {
            self.kept.pop_front();
        }
        self.kept.push_back((Arc::downgrade(doc), figures));
    }

    /// Goes over to the document `to` that was made from `from` with nothing added (a View or Snap & Glue setting).
    pub(crate) fn follow(&mut self, from: &Arc<Document>, to: &Arc<Document>) {
        if let Some(figures) = self.figures(from) {
            self.put(to, figures);
        }
        if let Some((held, _)) = self.checked.as_mut()
            && is(held, from)
        {
            *held = Arc::downgrade(to);
        }
    }
}

fn is(held: &Weak<Document>, doc: &Arc<Document>) -> bool {
    std::ptr::eq(held.as_ptr(), Arc::as_ptr(doc))
}
