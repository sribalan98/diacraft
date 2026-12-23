//! A page and a master as the judge of their carried items sees them (`Reader::judge_surfaces`): the two are judged alike, and this is what differs.

use std::sync::Arc;

use diacraft_doc::stamp::Stamp;
use diacraft_doc::{Connects, Document, Master, Page, SharedVec, Sheet};
use diacraft_opc::xml::El;
use diacraft_sheetxml::model::{Budget, CodecError, DecodeNote, decode_master, decode_page};

use super::no_blobs::NoBlobs;
use crate::carry::stamp::{self, SheetStamps};
use crate::carry::{Kind, shell, size};

/// A page or a master of a drawing: a sheet, connects and a data slot, under an id.
pub(super) trait Surface: Clone + Sized {
    /// The kind of the item that carries what one rides with.
    const KIND: Kind;
    /// What a warning calls one.
    const WHAT: &'static str;

    fn list(doc: &Document) -> &SharedVec<Arc<Self>>;
    fn list_mut(doc: &mut Document) -> &mut SharedVec<Arc<Self>>;
    fn id(&self) -> u32;
    fn sheet(&self) -> &Arc<Sheet>;
    fn connects(&self) -> &Connects;
    /// The stamp of what the file says of it.
    fn stamp(&self, sheets: &mut SheetStamps) -> Stamp;
    /// Whether its data slot holds anything that rides.
    fn rides(&self) -> bool;
    /// What its data slot costs to copy.
    fn slot_size(&self) -> u64;
    /// The shell of one, from the element of an item.
    fn decode(el: &El, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Self, CodecError>;
    /// Puts what rides in `shell` into this one. → how many places it could not find.
    fn put(&mut self, shell: &Self) -> usize;
}

impl Surface for Page {
    const KIND: Kind = Kind::Page;
    const WHAT: &'static str = "a page";

    fn list(doc: &Document) -> &SharedVec<Arc<Page>> {
        &doc.pages
    }

    fn list_mut(doc: &mut Document) -> &mut SharedVec<Arc<Page>> {
        &mut doc.pages
    }

    fn id(&self) -> u32 {
        self.id
    }

    fn sheet(&self) -> &Arc<Sheet> {
        &self.sheet
    }

    fn connects(&self) -> &Connects {
        &self.connects
    }

    fn stamp(&self, sheets: &mut SheetStamps) -> Stamp {
        stamp::page_stamp(self, sheets)
    }

    fn rides(&self) -> bool {
        shell::rides(&self.ext)
    }

    fn slot_size(&self) -> u64 {
        size::slot(&self.ext)
    }

    fn decode(el: &El, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Page, CodecError> {
        decode_page(el, &NoBlobs, budget, notes)
    }

    fn put(&mut self, shell: &Page) -> usize {
        shell::page_put(self, shell)
    }
}

impl Surface for Master {
    const KIND: Kind = Kind::Master;
    const WHAT: &'static str = "a master";

    fn list(doc: &Document) -> &SharedVec<Arc<Master>> {
        &doc.masters
    }

    fn list_mut(doc: &mut Document) -> &mut SharedVec<Arc<Master>> {
        &mut doc.masters
    }

    fn id(&self) -> u32 {
        self.id
    }

    fn sheet(&self) -> &Arc<Sheet> {
        &self.sheet
    }

    fn connects(&self) -> &Connects {
        &self.connects
    }

    fn stamp(&self, sheets: &mut SheetStamps) -> Stamp {
        stamp::master_stamp(self, sheets)
    }

    fn rides(&self) -> bool {
        shell::rides(&self.ext)
    }

    fn slot_size(&self) -> u64 {
        size::slot(&self.ext)
    }

    fn decode(el: &El, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Master, CodecError> {
        decode_master(el, &NoBlobs, budget, notes)
    }

    fn put(&mut self, shell: &Master) -> usize {
        shell::master_put(self, shell)
    }
}
