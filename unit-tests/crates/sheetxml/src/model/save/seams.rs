//! The doors of the save that tests use and the program does not: what an edit added to a model, the check of parts already made, and the parts of a
//! drawing held all at once.

use diacraft_container::Limits;
use diacraft_container::xml::El;
use diacraft_doc::Document;

use super::{check_held, check_package, check_part, part_cap, part_items_for, save_tree_items};
use crate::model::decode::part_lists;
use crate::model::decode::seams::check_decodes;
use crate::model::encode::{Caps, encode_capped, held_at_once};
use crate::model::weigh::grown;
use crate::model::{BlobSink, BlobSource, Budget, CodecError, Encoded};

/// What the edit that made `next` of `before` **added** to the model, at the least and as a figure that never counts a free, by the prices of [`held_bytes_of`](crate::model::held_bytes_of) and with the
/// characters the edit made: the shapes, sheets, sections, rows and strings of `next` that are not the very allocations `before` holds in the same places (a page, a chunk of a
/// list of shapes, a shape, a sheet, a section, a row and a string that an edit did not copy is the same pointer in both), each allocation once. A walk of what an edit copied
/// and not of the drawing, so an edit of one shape of a million costs a chunk of them. Stopped at the first count past `most`.
pub fn grown_bytes_until(before: &Document, next: &Document, most: u64) -> u64 {
    grown(before, next, most).bytes
}

/// What the parts `encoded` would be as a package, and whether an open at `limits` would take them: the check [`encode_for_save`] makes, on parts the caller
/// already has. `blobs` is where the bytes of the blobs the document part names are. Nothing is written; what is refused is [`CodecError::Limit`], in words.
pub fn preflight(encoded: &Encoded, blobs: &dyn BlobSource, limits: &Limits) -> Result<(), CodecError> {
    let lists = part_lists(&encoded.document)?;
    // The parts: each within the part cap and the tree cap of the reader, and with the blobs within the package.
    let mut bytes = 0u64;
    let parts = std::iter::once(&encoded.document).chain(encoded.pages.iter().map(|(_, e)| e)).chain(encoded.masters.iter().map(|(_, e)| e));
    for part in parts {
        bytes = bytes.saturating_add(check_part(part, limits)?);
    }
    let count = 1usize.saturating_add(lists.pages.len()).saturating_add(lists.masters.len());
    check_package(bytes, count, lists.blobs.iter().map(|b| b.size), lists.blobs.len(), limits)?;
    // The budget an open has, spent as an open spends it.
    let pages: Vec<&El> = encoded.pages.iter().map(|(_, e)| e).collect();
    let masters: Vec<&El> = encoded.masters.iter().map(|(_, e)| e).collect();
    check_decodes(&encoded.document, &pages, &masters, blobs, &mut Budget::for_open(limits), &mut Vec::new())
}

/// The parts of `doc`, as [`encode`](crate::model::encode::encode) makes them, **and only if an open at `limits` would take them** ([`preflight`]): the save calls this, with the limits of its
/// open ([`open_limits`](crate::model::open_limits)), and writes what it returns. A drawing that the open would refuse is refused here, in words, before a file is
/// written. `blobs` is both where the byte strings go and where the check finds them. This holds every part's tree at once; [`save_parts_owned`](crate::model::save_parts_owned) holds one.
pub fn encode_for_save<B: BlobSink + BlobSource>(doc: &Document, blobs: &mut B, limits: &Limits) -> Result<Encoded, CodecError> {
    doc.check_limits()?;
    let held = check_held(doc, limits)?;
    // Every part's tree is held at once, so the parts are held to the items one tree may have between them, whatever the budget's items (the time of a decode) are.
    let items = Budget::for_open(limits).items;
    let part_items = part_items_for(limits, held);
    let mut caps: Caps = held_at_once(part_items, part_cap(limits));
    caps.total_items = caps.total_items.min(save_tree_items(held));
    if items <= caps.total_items {
        (caps.total_items, caps.total_items_error) = (items, ("items in the drawing", items));
    }
    let encoded = encode_capped(doc, blobs, caps)?;
    preflight(&encoded, &*blobs, limits)?;
    Ok(encoded)
}
