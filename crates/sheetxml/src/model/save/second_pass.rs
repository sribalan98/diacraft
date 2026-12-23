//! The second pass of a save: each part made again, or held from the first pass, read as an open reads it, and handed over.

use diacraft_container::Limits;

use super::super::decode::Check;
use super::super::encode::{Encoder, NoSink};
use super::super::stream::ByteSink;
use super::first_pass::FirstLeft;
use super::{BlobSource, Budget, CodecError, PartRole, SaveCaps, SavedOwned};

/// The second pass: the budget an open has, spent in the order an open spends it (the document part first, then the pages and then the masters), each part
/// made again or held from the first pass, read as an open reads its bytes, and handed to `emit`. → what is left of the model's pool once all are read.
pub(super) fn second_pass<B: BlobSource>(
    left: FirstLeft<'_>,
    blobs: &B,
    limits: &Limits,
    caps: &SaveCaps,
    emit: &mut dyn FnMut(SavedOwned<'_>) -> Result<(), CodecError>,
) -> Result<u64, CodecError> {
    let FirstLeft { pass, document, state, mut kept } = left;
    let (doc, part_bytes, part_error, child) = (pass.doc, pass.caps.1, pass.part_error, pass.child);
    let (mut budget, mut notes) = (Budget::for_open(limits).holding_back(caps.held_back).capping_blobs(caps.blob_bytes), Vec::new());
    let mut check = Check::begin(&document, blobs, &mut budget, &mut notes)?;
    let (pages, masters) = (check.lists().pages.clone(), check.lists().masters.clone());
    let document_bytes = diacraft_container::xml::to_bytes(&document, &[], &[], true)?;
    drop(document);
    emit(SavedOwned { role: PartRole::Document, name: "", bytes: document_bytes, lists: Some(check.lists()) })?;
    let mut sink = NoSink;
    let mut again = Encoder::resume(&mut sink, state);
    again.set_byte_cap(part_bytes, part_error.0, part_error.1);
    for (at, (page, (id, name))) in doc.pages.iter().zip(&pages).enumerate() {
        let bytes = match kept.get_mut(at).and_then(Option::take) {
            Some(held) => held,
            None => {
                let mut out = ByteSink::new(part_bytes, part_error);
                again.page_stream(page, Some(child), &mut out)?;
                out.finish()?
            }
        };
        check.page_bytes(&bytes, *id)?;
        emit(SavedOwned { role: PartRole::Page { id: *id }, name, bytes, lists: None })?;
    }
    for (at, (master, (id, name))) in doc.masters.iter().zip(&masters).enumerate() {
        let bytes = match kept.get_mut(doc.pages.len().saturating_add(at)).and_then(Option::take) {
            Some(held) => held,
            None => {
                let mut out = ByteSink::new(part_bytes, part_error);
                again.master_stream(master, Some(child), &mut out)?;
                out.finish()?
            }
        };
        check.master_bytes(&bytes, *id)?;
        emit(SavedOwned { role: PartRole::Master { id: *id }, name, bytes, lists: None })?;
    }
    check.finish()?;
    Ok(budget.headroom())
}
