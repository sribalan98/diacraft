//! A decode that keeps nothing, run a part at a time as the parts are made: the save's check ([`super::save_parts`](crate::model::save_parts)).

use diacraft_container::xml::El;

use super::super::save::items_and_depth;
use super::super::share::Sharing;
use super::super::vocab::el;
use super::super::{BlobSource, Budget, CodecError, DecodeNote, PartLists};
use super::{Dec, PartContext, finish, part_lists, part_scope};

/// A decode that keeps nothing, run a part at a time as the parts are made: the save's check ([`super::save_parts`](crate::model::save_parts)). It spends the budget by the steps
/// [`decode_from`](crate::model::decode::decode_from) does, in the same order (the document part first, then each page, then each master), and keeps no unit of what it reads ([`Sharing::Count`]).
pub(in crate::model) struct Check<'b> {
    pub(super) dec: Dec<'b>,
    lists: PartLists,
    /// What the document part's tree takes of the model's pool beyond what is free, held back for as long as the pages and masters are read ([`Budget::reserve_tree`](crate::model::budget::Budget::reserve_tree)), as an
    /// open holds it: a check that did not would pass a drawing the open refuses.
    held_back: u64,
}

impl<'b> Check<'b> {
    /// Begins the check with the document part, which is read, charged and let go.
    pub(in crate::model) fn begin(
        document: &El,
        blobs: &'b dyn BlobSource,
        budget: &'b mut Budget,
        notes: &'b mut Vec<DecodeNote>,
    ) -> Result<Check<'b>, CodecError> {
        let lists = part_lists(document)?;
        let mut dec = Dec::new(budget, notes, blobs).sharing(Sharing::Count);
        dec.records = Some(PartContext::new(&lists).records);
        let held_back = dec.budget.reserve_tree(items_and_depth(document).0)?;
        dec.begin_part("document");
        let sc = part_scope(&mut dec, document, el::DOCUMENT, "document")?;
        drop(dec.document(document, &sc)?);
        Ok(Check { dec, lists, held_back })
    }

    /// What the document part lists.
    pub(in crate::model) fn lists(&self) -> &PartLists {
        &self.lists
    }

    /// Reads and lets go the page part `tree`, which is the page whose `ID` is `id`.
    pub(in crate::model) fn page(&mut self, tree: &El, id: u32) -> Result<(), CodecError> {
        self.dec.read_page(tree, id).map(drop)
    }

    /// Reads and lets go the master part `tree`.
    pub(in crate::model) fn master(&mut self, tree: &El, id: u32) -> Result<(), CodecError> {
        self.dec.read_master(tree, id).map(drop)
    }

    /// Reads and lets go the page part whose bytes are `bytes`, as a stream of the children of its root (what an open does of a source that holds the part as bytes).
    pub(in crate::model) fn page_bytes(&mut self, bytes: &[u8], id: u32) -> Result<(), CodecError> {
        self.dec.read_page_bytes(bytes, id).map(drop)
    }

    /// Reads and lets go the master part whose bytes are `bytes`.
    pub(in crate::model) fn master_bytes(&mut self, bytes: &[u8], id: u32) -> Result<(), CodecError> {
        self.dec.read_master_bytes(bytes, id).map(drop)
    }

    /// Ends the check: what was lost, counted, is one more item.
    pub(in crate::model) fn finish(self) -> Result<(), CodecError> {
        self.dec.budget.release_tree(self.held_back);
        finish(self.dec)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/decode/check/tests.rs"]
mod tests;
