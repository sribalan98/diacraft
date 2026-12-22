//! Decoding: the trees of the vocabulary (`vocab.rs`) back to the model, within a [`Budget`], so that a hostile part is refused before it is built.
//!
//! Every element costs one item and each attribute one; a text, a name or a kept string costs its bytes; a formula costs
//! [`FORMULA_NODE_BYTES`](super::FORMULA_NODE_BYTES) a node of its parse, which is limited to what is left; a picture costs the size its record
//! states, before it is fetched. A cap of the model is checked where the thing it counts is made, and the finished document once more
//! ([`Document::check_limits`]), as both formats' readers do. What a newer build wrote is kept on the object it sat in (`ext.native`), or for a
//! record with no slot in its owner's slot under the record's kind and key, and is written back where it was (`docs/diacraft-format.md` 5.3;
//! `ext.rs`); content with no place at all is counted in one [`DecodeNote::Unknown`]. A kept or unknown element is copied with a stack of its
//! own (`kept.rs`); only the shape tree recurses, one small frame a level to the model's cap of 200, and the depth is checked before the frame
//! is made.

mod check;
mod child_loop;
mod dec;
mod keyed_list;
mod ours;
mod part_context;
mod shape_fields;
mod slices;

pub use dec::DEF_ENTRY_BYTES;
pub use part_context::PartContext;

use std::borrow::Borrow;
use std::collections::HashSet;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Document, MAX_MASTERS, MAX_PAGES, Master, Page, Section, Shape, Sheet, Style};
use diacraft_sort::SharedSort as _;

use super::escape::base64_string;
use super::share::Sharing;
use super::stamp::Stamp;
use super::vocab::{at, el};
use super::{BlobId, BlobRecord, BlobSource, Budget, CodecError, DecodeNote, PartLists, PartSource, URN};
use crate::sheet::ns::{MAX_PREFIXES_PER_ELEMENT, Scope, frame_bytes};

pub(super) use check::Check;
pub(super) use child_loop::ChildLoop;
pub(crate) use dec::Dec;
pub(super) use keyed_list::KeyedList;
pub(crate) use ours::Ours;
use shape_fields::ShapeFields;
use slices::Slices;

macro_rules! fragment {
    ($(#[$doc:meta])* $name:ident, $method:ident, $ret:ty) => {
        $(#[$doc])*
        pub fn $name(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<$ret, CodecError> {
            let mut dec = Dec::new(budget, notes, blobs);
            let sc = fragment_scope(&mut dec, el)?;
            let out = dec.$method(el, &sc)?;
            finish(dec)?;
            Ok(out)
        }
    };
}

fragment!(
    /// A style, from the element [`encode_style`](super::encode_style) made, within `budget`.
    decode_style,
    style,
    Style
);

fragment!(
    /// A sheet, from the element [`encode_sheet`](super::encode_sheet) made, within `budget`.
    decode_sheet,
    sheet,
    Sheet
);

/// The children of which an element holds at most one, by local name: a second is not read (see [`Dec::children`]).
const ONCE: [&str; 19] = [
    el::PROPS,
    el::SHEET,
    el::SOLUTION,
    el::SHAPE_DATA_SETS,
    el::VSDX_HELD,
    el::EXT,
    el::FOREIGN,
    el::TEXT,
    el::PICTURE,
    el::MANIFEST,
    el::PROPS_REST,
    el::EXTRA,
    el::SETTINGS,
    el::META,
    el::DRAWING_PAGE_STYLE,
    el::MASTER_PAGE_ATTRS,
    el::LAYOUT_PROPS,
    el::UNITS,
    el::UNMAPPED,
];

/// A unit of a sheet that the decoder can read: a sheet or a section.
pub(super) trait DecodeUnit: Sized {
    fn decode(dec: &mut Dec<'_>, e: &El, sc: &Scope<Ours>) -> Result<Self, CodecError>;
}

impl DecodeUnit for Sheet {
    fn decode(dec: &mut Dec<'_>, e: &El, sc: &Scope<Ours>) -> Result<Sheet, CodecError> {
        dec.sheet(e, sc)
    }
}

impl DecodeUnit for Section {
    fn decode(dec: &mut Dec<'_>, e: &El, sc: &Scope<Ours>) -> Result<Section, CodecError> {
        dec.section(e, sc)
    }
}

pub(super) fn limit(what: &'static str, max: usize) -> CodecError {
    CodecError::Limit { what, max: u64::try_from(max).unwrap_or(u64::MAX) }
}

// ---------------------------------------------------------------------------------------------------------------------- the public functions

/// The scope of a fragment's root: the root is the codec's own, under whatever prefix (or none) it was written, and declares what it declares.
fn fragment_scope(dec: &mut Dec<'_>, root: &El) -> Result<Scope<Ours>, CodecError> {
    let declaration = match root.name.split_once(':') {
        Some((prefix, _)) => format!("xmlns:{prefix}"),
        None => "xmlns".to_owned(),
    };
    let above = El { name: "x".to_owned(), attrs: vec![(declaration, URN.to_owned())], children: Vec::new() };
    dec.enter(&Scope::<Ours>::empty().enter(&above), root)
}

/// What the frame of `e` costs, when it declares a namespace or a prefix: the frame, each prefix, and the bytes of the names (kept in the frame and in the table
/// of open frames) and of the namespaces. `None` for an element that declares nothing, which makes no frame. An element that declares more prefixes than
/// [`MAX_PREFIXES_PER_ELEMENT`] is refused, as the count is made and before any table is.
fn frame_charge(e: &El) -> Result<Option<u64>, CodecError> {
    let (mut any, mut prefixes, mut bytes) = (false, 0usize, 0u64);
    for (k, v) in &e.attrs {
        if k == "xmlns" {
            any = true;
            bytes = bytes.saturating_add(u64::try_from(v.len()).unwrap_or(u64::MAX));
        } else if let Some(prefix) = k.strip_prefix("xmlns:") {
            any = true;
            prefixes = prefixes.saturating_add(1);
            if prefixes > MAX_PREFIXES_PER_ELEMENT {
                return Err(limit("namespace prefixes declared by one element", MAX_PREFIXES_PER_ELEMENT));
            }
            bytes = bytes.saturating_add(u64::try_from(prefix.len().saturating_mul(2).saturating_add(v.len())).unwrap_or(u64::MAX));
        }
    }
    Ok(any.then(|| frame_bytes(prefixes, bytes)))
}

/// The scope inside `e`, for a part read with no budget: the cap on what one element declares holds, and nothing is charged.
fn enter_checked(sc: &Scope<Ours>, e: &El) -> Result<Scope<Ours>, CodecError> {
    frame_charge(e)?;
    Ok(sc.enter(e))
}

/// The scope inside the root of a part, which declares the namespace itself, and whether the root is the element `local`.
fn part_scope(dec: &mut Dec<'_>, root: &El, local: &'static str, part: &'static str) -> Result<Scope<Ours>, CodecError> {
    let sc = dec.enter(&Scope::<Ours>::empty(), root)?;
    if !sc.is(root, local) {
        return Err(CodecError::malformed(part, "the root element is not the one this part holds"));
    }
    Ok(sc)
}

fn finish(mut dec: Dec<'_>) -> Result<(), CodecError> {
    dec.flush_pending();
    if dec.unknown > 0 {
        dec.budget.charge_items(1)?;
        dec.notes.push(DecodeNote::Unknown { count: dec.unknown });
    }
    Ok(())
}

/// What the document part lists: the part of each page and each master, and each blob. Read without a budget: the lists are capped (a page list at the
/// model's pages, a master list at its masters, the blobs at a package's entries), so what is made is bounded by the part's own cap.
pub fn part_lists(document: &El) -> Result<PartLists, CodecError> {
    let sc = enter_checked(&Scope::<Ours>::empty(), document)?;
    if !sc.is(document, el::DOCUMENT) {
        return Err(CodecError::malformed("document", "the root element is not the one this part holds"));
    }
    let mut lists = PartLists { pages: Vec::new(), masters: Vec::new(), blobs: Vec::new() };
    let mut seen: HashSet<u32> = HashSet::new();
    for child in document.elements() {
        part_list_entry(child, &sc, &mut lists, &mut seen)?;
    }
    lists.blobs.shared_sort_by_key(|r| r.id);
    Ok(lists)
}

/// One page, master or blob element of the document part, added to `lists`.
fn part_list_entry(child: &El, sc: &Scope<Ours>, lists: &mut PartLists, seen: &mut HashSet<u32>) -> Result<(), CodecError> {
    let csc = enter_checked(sc, child)?;
    if !csc.is_ours(child) {
        return Ok(());
    }
    let local = child.local();
    if local != el::PAGE_REF && local != el::MASTER_REF && local != el::BLOB {
        return Ok(());
    }
    let mut id = 0u32;
    let mut part = String::new();
    let (mut path, mut media_type, mut size, mut stamp) = (String::new(), String::new(), 0u64, None);
    let bad = |why: &'static str| CodecError::malformed("document", why);
    let mut fields = |k: &str, v: &str| -> Result<(), CodecError> {
        match k {
            at::ID => id = v.parse().map_err(|_| bad("a number that is not a number"))?,
            at::PART => part = v.to_owned(),
            at::PATH => path = v.to_owned(),
            at::MEDIA_TYPE => media_type = v.to_owned(),
            at::SIZE => size = v.parse().map_err(|_| bad("a number that is not a number"))?,
            at::STAMP => stamp = Some(Stamp::parse(v).ok_or_else(|| bad("a stamp that is not 16 lowercase hex digits"))?),
            _ => {}
        }
        Ok(())
    };
    for (k, v) in &child.attrs {
        if k == "xmlns" || k.starts_with("xmlns:") {
            continue;
        }
        match k.strip_suffix(at::B64_SUFFIX) {
            Some(base) => fields(base, &base64_string(v).ok_or_else(|| bad("base64 text that is not base64 of text"))?)?,
            None => fields(k, v)?,
        }
    }
    for long in child.elements() {
        let lsc = enter_checked(&csc, long)?;
        if !long.is(el::LONG) || !lsc.is_ours(long) {
            continue;
        }
        let name = long.attr(at::N_LONG).unwrap_or("");
        let b64 = long.attr(at::B64).is_some_and(|f| f == "1" || f == "true");
        let text: String =
            long.children.iter().filter_map(|n| if let Node::Text(t) | Node::CData(t) = n { Some(t.as_str()) } else { None }).collect();
        let text = if b64 { base64_string(&text).ok_or_else(|| bad("base64 text that is not base64 of text"))? } else { text };
        fields(name, &text)?;
    }
    match local {
        l if l == el::PAGE_REF => {
            if lists.pages.len() >= MAX_PAGES {
                return Err(limit("pages", MAX_PAGES));
            }
            lists.pages.push((id, part));
        }
        l if l == el::MASTER_REF => {
            if lists.masters.len() >= MAX_MASTERS {
                return Err(limit("masters", MAX_MASTERS));
            }
            lists.masters.push((id, part));
        }
        _ => {
            if lists.blobs.len() >= diacraft_container::limits::MAX_PARTS {
                return Err(limit("blobs", diacraft_container::limits::MAX_PARTS));
            }
            if !seen.insert(id) {
                return Err(bad("a blob number used twice"));
            }
            let Some(stamp) = stamp else { return Err(bad("a blob with no stamp")) };
            lists.blobs.push(BlobRecord { id: BlobId(id), path, media_type, size, stamp });
        }
    }
    Ok(())
}

/// The document part alone: the document with **no pages and no masters**, for a reader that reads those parts one at a time when they are asked for. What
/// it charges and notes is what [`decode_from`] does of the document part, and the room of its tree is given back when it ends, since no part is read while
/// the tree is held.
pub fn decode_document_part(
    document: &El,
    context: &PartContext,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Document, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.records = Some(Arc::clone(&context.records));
    let held_back = dec.budget.reserve_tree(super::save::items_and_depth(document).0)?;
    dec.begin_part("document");
    let sc = part_scope(&mut dec, document, el::DOCUMENT, "document")?;
    let doc = dec.document(document, &sc)?;
    dec.budget.release_tree(held_back);
    finish(dec)?;
    Ok(doc)
}

/// One master part of a package from its bytes, read as [`decode_from`] reads it (a stream of the children of its root), with nothing shared with any
/// other part: the master whose `ID` the list gives as `id`.
pub fn decode_master_part(
    bytes: &[u8],
    id: u32,
    context: &PartContext,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Master, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.records = Some(Arc::clone(&context.records));
    let master = dec.read_master_bytes(bytes, id)?;
    finish(dec)?;
    Ok(master)
}

/// [`decode_master_part`], for a page part.
pub fn decode_page_part(
    bytes: &[u8],
    id: u32,
    context: &PartContext,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Page, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.records = Some(Arc::clone(&context.records));
    let page = dec.read_page_bytes(bytes, id)?;
    finish(dec)?;
    Ok(page)
}

/// A document from its parts: the document part, the pages' parts and the masters' parts, in the order `part_lists` names them, with the blobs from `blobs`.
/// A lost blob is a note and not a refusal; anything else the vocabulary does not allow, and anything past `budget`, is an error and builds nothing that
/// is kept.
pub fn decode(
    document: &El,
    pages: &[&El],
    masters: &[&El],
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Document, CodecError> {
    decode_from(document, &mut Slices { pages, masters }, blobs, budget, notes)
}

/// [`decode`], with the parts asked for one at a time from `parts` ([`PartSource`]): each part's tree is let go before the next is asked for, so a decode holds the
/// document part, one part and the model it is making, and not every part's tree.
pub fn decode_from<S: PartSource>(
    document: &El,
    parts: &mut S,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Document, CodecError> {
    decode_parts(document, parts, blobs, budget, notes, true)
}

/// A decode that keeps nothing of the pages and masters it reads: each is read, charged to `budget`, and let go before the next, so that what it holds at the
/// most is the document and one part. What it says is what [`decode`] would say of the same parts and the same budget: the save's pre-flight, which refuses a
/// model that an open would refuse (`crate::model::preflight`).
pub fn check_decodes(
    document: &El,
    pages: &[&El],
    masters: &[&El],
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<(), CodecError> {
    check_decodes_from(document, &mut Slices { pages, masters }, blobs, budget, notes)
}

/// [`check_decodes`], with the parts asked for one at a time from `parts`.
pub fn check_decodes_from<S: PartSource>(
    document: &El,
    parts: &mut S,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<(), CodecError> {
    decode_parts(document, parts, blobs, budget, notes, false).map(drop)
}

/// How a decode shares what it reads: it keeps the copy of each unit when it makes the document (an open), and the cost of each and nothing more when it only
/// checks (the save's check).
fn sharing_for(keep: bool) -> Sharing {
    if keep { Sharing::Keep } else { Sharing::Count }
}

fn decode_parts<S: PartSource>(
    document: &El,
    parts: &mut S,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
    keep: bool,
) -> Result<Document, CodecError> {
    let lists = part_lists(document)?;
    if let Some((pages, masters)) = parts.counts()
        && (lists.pages.len() != pages || lists.masters.len() != masters)
    {
        return Err(CodecError::malformed("document", "the lists name other parts than were given"));
    }
    let mut dec = Dec::new(budget, notes, blobs).sharing(sharing_for(keep));
    dec.records = Some(PartContext::new(&lists).records);
    // The document part's tree is held by the caller for as long as the pages are read: what it has beyond what is free is held back from the model's pool.
    let held_back = dec.budget.reserve_tree(super::save::items_and_depth(document).0)?;
    dec.begin_part("document");
    let sc = part_scope(&mut dec, document, el::DOCUMENT, "document")?;
    let mut doc = dec.document(document, &sc)?;
    let mut page_list: Vec<Arc<Page>> = Vec::with_capacity(if keep { lists.pages.len() } else { 0 });
    for (index, (id, name)) in lists.pages.iter().enumerate() {
        // The tree is let go before the next part is asked for: a decode holds one part's tree at a time.
        let page = match parts.page_bytes(index, name)? {
            // A source that holds the part as bytes is read as a stream of the children of its root, one child's tree at a time.
            Some(bytes) => dec.read_page_bytes(bytes.as_ref(), *id)?,
            None => {
                let tree = parts.page(index, name)?;
                dec.read_page(tree.borrow(), *id)?
            }
        };
        if keep {
            page_list.push(Arc::new(page));
        }
    }
    let mut master_list: Vec<Arc<Master>> = Vec::with_capacity(if keep { lists.masters.len() } else { 0 });
    for (index, (id, name)) in lists.masters.iter().enumerate() {
        let master = match parts.master_bytes(index, name)? {
            Some(bytes) => dec.read_master_bytes(bytes.as_ref(), *id)?,
            None => {
                let tree = parts.master(index, name)?;
                dec.read_master(tree.borrow(), *id)?
            }
        };
        if keep {
            master_list.push(Arc::new(master));
        }
    }
    dec.budget.release_tree(held_back);
    let have: HashSet<u32> = doc.parts.iter().filter_map(|p| p.kept_blob()).collect();
    let held = dec.kept_blob_parts(|number| have.contains(&number));
    finish(dec)?;
    if keep {
        doc.pages = page_list.into_iter().collect();
        doc.masters = master_list.into_iter().collect();
        for part in held {
            doc.parts.push(Arc::new(part));
        }
        doc.check_limits()?;
    }
    Ok(doc)
}

/// A held value, from the element [`encode_held`](super::encode_held) made, within `budget`. What the value's record kept unknown has no owner here to be
/// kept in, so it is counted as unknown.
pub fn decode_held(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<diacraft_doc::Held, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.begin_part("held");
    let sc = fragment_scope(&mut dec, el)?;
    let out = dec.held(el, &sc, &mut super::ext::Ordinals::default())?;
    let lost = u64::try_from(dec.keyed.entries.len()).unwrap_or(u64::MAX);
    dec.unknown = dec.unknown.saturating_add(lost);
    finish(dec)?;
    Ok(out)
}

/// A shape and what is under it, from the element [`encode_shape`](super::encode_shape) made, within `budget`. The depth is counted from this shape as the
/// first level.
pub fn decode_shape(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Shape, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.begin_part("shape");
    let sc = fragment_scope(&mut dec, el)?;
    let out = dec.shape(el, &sc, 1)?;
    finish(dec)?;
    Ok(out)
}

/// Where a data set's rows came from, from an element made by [`encode_data_source`](super::encode_data_source), within `budget`.
pub fn decode_data_source(el: &El, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<diacraft_doc::data_sets::Source, CodecError> {
    let blobs = super::MemBlobs::default();
    let mut dec = Dec::new(budget, notes, &blobs);
    dec.begin_part("data-source");
    let sc = fragment_scope(&mut dec, el)?;
    if !sc.is(el, super::vocab::el::DATA_SOURCE) {
        return Err(dec.bad("an element that is not a data source"));
    }
    let out = dec.data_source(el, &sc)?;
    finish(dec)?;
    Ok(out)
}

/// A page, from a part's tree made by [`encode_page`](super::encode_page), within `budget`.
pub fn decode_page(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Page, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    let sc = part_scope(&mut dec, el, super::vocab::el::PAGE, "page")?;
    let out = dec.page(el, &sc)?;
    finish(dec)?;
    Ok(out)
}

/// A master, from a part's tree made by [`encode_master`](super::encode_master), within `budget`.
pub fn decode_master(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Master, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    let sc = part_scope(&mut dec, el, super::vocab::el::MASTER, "master")?;
    let out = dec.master(el, &sc)?;
    finish(dec)?;
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/decode/tests.rs"]
mod tests;
