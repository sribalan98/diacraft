//! A master body in DiaCraft's document file, and the sheets of the file's entries, written and read by the whole-model codec
//! (`diacraft_sheetxml::model`; `docs/diacraft-format.md` section 3).
//!
//! A `master` of the file is the codec's master element ([`master_el`]): it declares DiaCraft's namespace itself, holds its shapes directly and
//! writes a kept element as data, so that nothing a master or a shape holds is left out. A `sheet` of an entry is the codec's sheet element
//! ([`sheet_node`]). A picture a shape of a master shows is a `blob` of the file, once however many shapes show it ([`blob_els`], [`read_pictures`]).
//!
//! **Costs.** A decode is given the reader's whole room and charged what it spent, whether it ended or was refused as damaged ([`decode_in`]): no
//! file is read for less than it cost, and a damaged master is left out with a word and is no error. A write holds the memory of the trees it is
//! going to make before it makes them ([`tree_bytes`]).

mod no_blobs;
mod ours;
mod pictures;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Master, Shape, Sheet};
use diacraft_sheetxml::Scope;
use diacraft_sheetxml::model::cost::TREE_ITEM_BYTES;
use diacraft_sheetxml::model::{
    BlobId, Budget, CodecError, DecodeNote, MemBlobs, decode_master, decode_shape, decode_sheet, encode_master, encode_shape, encode_sheet,
};
use diacraft_sheetxml::passthrough::canonical_u32;

use crate::error::{LimitKind, OdgError};
use crate::figures::Figures;
use crate::read::{ITEM_BYTES, Reader};
use crate::write::WriteError;
pub(crate) use no_blobs::NoBlobs;
pub(crate) use ours::Ours;
pub(crate) use pictures::Pictures;

/// The prefix the document file's elements are written under.
pub(crate) const P: &str = "diacraft";

// ------------------------------------------------------------------------------------------------------------------ base64

/// The standard alphabet of base64, with padding.
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The most items the codec's tree has for one shape, as the figures count it: the shape element and its ten attributes, its sheet element and the five of its own, the
/// `text` element, the `foreign` element with its two attributes and the picture with its three, and the slot of the shape.
const SHAPE_ITEMS: u64 = 26;
/// For one cell: the element, its six attributes, the `extra` element and its attribute, and the cell's slot.
const CELL_ITEMS: u64 = 10;
/// For one node the figures count (a section, a row, a kept attribute, a kept node, a connection): the most of them is a section or a row, an element and five attributes, and
/// a connection (an element and six).
const NODE_ITEMS: u64 = 8;
/// For one piece of a shape's text (a run of characters, a marker, a field, a kept node): the most is a field or a kept node of four.
const PART_ITEMS: u64 = 5;
/// For one master: the element, its eight attributes, and its sheet with its own five.
const MASTER_ITEMS: u64 = 16;
/// What the file made of an item of its tree takes in bytes: the name of an element or an attribute and the marks round them, at the least and the most a name is.
const OUT_ITEM_BYTES: u64 = 48;

// ------------------------------------------------------------------------------------------------------------------ reading

pub(crate) type Sc = Scope<Ours>;

/// Base64 of `bytes` (RFC 4648, with padding, no line breaks).
pub(crate) fn base64_text(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = u32::from(chunk.first().copied().unwrap_or(0)) << 16
            | u32::from(chunk.get(1).copied().unwrap_or(0)) << 8
            | u32::from(chunk.get(2).copied().unwrap_or(0));
        let at = |shift: u32| char::from(B64[((n >> shift) & 63) as usize]);
        out.push(at(18));
        out.push(at(12));
        out.push(if chunk.len() > 1 { at(6) } else { '=' });
        out.push(if chunk.len() > 2 { at(0) } else { '=' });
    }
    out
}

/// The decoder of base64 text the reader has, over the pieces of the characters (white space is skipped).
pub(crate) fn base64_decoded(text: &str) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(text.len() / 4 * 3);
    let (mut acc, mut bits, mut pad) = (0u32, 0u32, 0usize);
    for c in text.chars().filter(|c| !c.is_ascii_whitespace()) {
        let v = match c {
            'A'..='Z' => c as u32 - 'A' as u32,
            'a'..='z' => c as u32 - 'a' as u32 + 26,
            '0'..='9' => c as u32 - '0' as u32 + 52,
            '+' => 62,
            '/' => 63,
            '=' => {
                pad += 1;
                continue;
            }
            _ => return None,
        };
        if pad > 0 {
            return None;
        }
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((acc >> bits) & 0xFF).ok()?);
        }
    }
    (pad <= 2).then_some(out)
}

// ------------------------------------------------------------------------------------------------------------------ writing

/// A codec refusal, as the save's: a cap is a limit with its figure, and a tree the codec found damaged or XML cannot hold is the writer's own words.
pub(crate) fn write_refusal(e: CodecError) -> WriteError {
    match e {
        CodecError::Limit { what, max } => WriteError::Limit { what, max },
        CodecError::Malformed { why, .. } => WriteError::Unsupported(why),
        CodecError::Xml(_) => WriteError::Unsupported("a document file with a character XML cannot hold"),
    }
}

/// A master with its body, as the codec's master element: the pictures its shapes show are put in `blobs`, each distinct one once. Refused in words for a master past
/// a cap of the model (the shapes nested deeper than the model holds them, a cell name too long, too many shapes in a part).
pub(crate) fn master_el(master: &Master, blobs: &mut MemBlobs) -> Result<El, WriteError> {
    encode_master(master, blobs).map_err(write_refusal)
}

/// A shape whole, as the codec's `shape` element, for the marker of an entry: the pictures it shows are put in `blobs`.
pub(crate) fn shape_node(shape: &Shape, blobs: &mut MemBlobs) -> Result<El, WriteError> {
    encode_shape(shape, blobs).map_err(write_refusal)
}

/// A sheet as the codec's sheet element, for an entry of the file.
pub(crate) fn sheet_node(sheet: &Sheet) -> Result<El, WriteError> {
    encode_sheet(sheet, &mut NoBlobs).map_err(write_refusal)
}

/// The `blob` elements of the pictures the masters showed, in the order of their numbers: the number and the bytes as base64 text.
pub(crate) fn blob_els(blobs: &MemBlobs) -> Vec<El> {
    (0..blobs.len())
        .filter_map(|at| {
            let id = BlobId(u32::try_from(at).ok()?);
            let (bytes, _) = blobs.entry(id)?;
            Some(El {
                name: format!("{P}:blob"),
                attrs: vec![("id".to_owned(), id.0.to_string())],
                children: if bytes.is_empty() { Vec::new() } else { vec![Node::Text(base64_text(bytes))] },
            })
        })
        .collect()
}

/// What the trees of the codec for the masters whose figures are `figures` hold at the most, in bytes, **counted from the models before any tree is made**: every unit the
/// figures count at the most items the vocabulary makes of it, each item at the codec's price for a tree item and the bytes the file made of it, the text of the models
/// three times (the tree's copy, the file's, and the slack of the buffer the file grows in), and the pictures three times as base64 (the text in the tree, the file's, and the
/// slack). What the slots of an `.odg` hold (`ext`) is no figure of the walk yet, and is a later task's to add when it fills them.
pub(crate) fn tree_bytes(figures: &Figures, masters: u64) -> u64 {
    let parts = figures.steps.saturating_sub(figures.shapes).saturating_sub(figures.cells).saturating_sub(figures.nodes);
    let items = figures
        .shapes
        .saturating_mul(SHAPE_ITEMS)
        .saturating_add(figures.cells.saturating_mul(CELL_ITEMS))
        .saturating_add(figures.nodes.saturating_mul(NODE_ITEMS))
        .saturating_add(parts.saturating_mul(PART_ITEMS))
        .saturating_add(masters.saturating_mul(MASTER_ITEMS));
    items
        .saturating_mul(TREE_ITEM_BYTES.saturating_add(OUT_ITEM_BYTES))
        .saturating_add(figures.text_bytes.saturating_mul(3))
        .saturating_add(figures.media_bytes.saturating_mul(3))
}

/// The bytes of the text of `el`, counted without copying it.
fn text_bytes(el: &El) -> usize {
    el.children
        .iter()
        .map(|n| match n {
            Node::Text(t) | Node::CData(t) => t.len(),
            _ => 0,
        })
        .fold(0usize, usize::saturating_add)
}

/// The bytes of picture a blob whose text is `encoded` bytes long is charged before its text is decoded: **the most its text can decode to**, three bytes for four characters
/// and the bytes the characters past the last four make (six bits each, a byte for each eight: `encoded * 3 / 4`), as the `.odg` reader charges an inline picture. A text with
/// blanks or padding decodes to fewer. (A quarter of the characters, three bytes each, would leave out the one or two bytes of a text with no
/// padding.)
pub(crate) fn picture_bytes(encoded: usize) -> u64 {
    u64::try_from(encoded).unwrap_or(u64::MAX).saturating_mul(3) / 4
}

/// The `blob` children of the file's root, each charged **before it is decoded**: its element and attributes, the bytes the text stands for against the budget of pictures,
/// and the text itself by its bytes. A blob whose number was named before is read, charged, and left out (the first stands), and so is one with no number or whose text is not
/// base64: the masters that name it find no picture and say so.
pub(crate) fn read_pictures(r: &mut Reader<'_>, root: &El, sc: &Sc) -> Result<Pictures, OdgError> {
    let mut by_id: HashMap<u32, Arc<[u8]>> = HashMap::new();
    for child in root.elements() {
        if !sc.enter(child).is(child, "blob") {
            continue;
        }
        r.saw_element();
        r.take_items(1 + child.attrs.len())?;
        let encoded = text_bytes(child);
        // The bytes the text stands for are charged to the pictures' budget before they are made.
        let size = picture_bytes(encoded);
        match r.media_left.checked_sub(size) {
            Some(left) => r.media_left = left,
            None => return Err(OdgError::TooComplex { what: "bytes of pictures", max: r.limits.max_media_bytes }),
        }
        r.take_model_bytes(encoded)?;
        let Some(id) = child.attr("id").and_then(canonical_u32) else { continue };
        if by_id.contains_key(&id) {
            continue;
        }
        // The text of one node is decoded where it stands: a copy of it would be a second copy of the largest string the file holds.
        let decoded = match child.children.as_slice() {
            [Node::Text(text)] => base64_decoded(text),
            _ => base64_decoded(&child.text()),
        };
        if let Some(bytes) = decoded {
            by_id.insert(id, Arc::from(bytes));
        }
    }
    Ok(Pictures(by_id))
}

/// The room a decode of the codec is given: the reader's items, and the bytes of model they stand for. The pictures are charged where they are read, so the budget of
/// blobs of the decode is not the limit of anything.
fn room(r: &Reader<'_>) -> Budget {
    let items = u64::try_from(r.items_room()).unwrap_or(u64::MAX);
    Budget::new(items, items.saturating_mul(ITEM_BYTES as u64), u64::MAX / 2)
}

/// Charges the reader what a decode spent: the items, and the bytes of the model as the items they stand for.
fn settle(r: &mut Reader<'_>, before: &Budget, after: &Budget) -> Result<(), OdgError> {
    let items = before.items.saturating_sub(after.items);
    let bytes = before.bytes.saturating_sub(after.bytes);
    r.saw_elements(items);
    r.take_items(usize::try_from(items).unwrap_or(usize::MAX))?;
    r.take_model_bytes(usize::try_from(bytes).unwrap_or(usize::MAX))
}

/// What the codec's refusal of a decode is to the reader: its budget is the reader's items and bytes, which refuse the drawing. What it found damaged, and a cap of the
/// model it is past, is the `Ok`, the words for it.
fn refusal(r: &Reader<'_>, e: CodecError) -> Result<&'static str, OdgError> {
    match e {
        CodecError::Limit { what: "items in the drawing" | "bytes of the model in memory", .. } => {
            Err(OdgError::Limit { kind: LimitKind::Items, max: r.limits.max_items as u64 })
        }
        // A cap of the model that the master or the sheet is past (a shape nested deeper than the model holds one, a kept element past its depth) makes that one element
        // damaged, as a master the codec finds malformed is: **reading never fails the drawing for what the document file holds**, and the items and
        // the bytes of the reader's room are the only refusals.
        CodecError::Limit { .. } => Ok("it is past a limit of the model"),
        CodecError::Malformed { why, .. } => Ok(why),
        CodecError::Xml(_) => Ok("a tree that XML cannot hold"),
    }
}

/// Runs one decode of the codec within the reader's room and charges the reader what it spent. A damaged element (the codec's `Malformed`) is left out with a word, as a
/// theme that is not base64 is, and is `None`: no file is read for less than the work it was, and the drawing reads from its markup. The notes the codec gives are words.
fn decode_in<T>(
    r: &mut Reader<'_>,
    kind: &'static str,
    run: impl FnOnce(&mut Budget, &mut Vec<DecodeNote>) -> Result<T, CodecError>,
) -> Result<Option<T>, OdgError> {
    decode_in_at(r, &format!("a {kind} in DiaCraft's document file"), run)
}

/// [`decode_in`] for a fragment that is not an element of the document file (a shape's data on its own style): `what` says what it is, in the words of the note.
pub(crate) fn decode_in_at<T>(
    r: &mut Reader<'_>,
    what: &str,
    run: impl FnOnce(&mut Budget, &mut Vec<DecodeNote>) -> Result<T, CodecError>,
) -> Result<Option<T>, OdgError> {
    decode_with(r, ("diacraft_file_unreadable", what), run)
}

/// [`decode_in_at`], with the class of the warning a damaged element gives.
fn decode_with<T>(
    r: &mut Reader<'_>,
    (class, what): (&'static str, &str),
    run: impl FnOnce(&mut Budget, &mut Vec<DecodeNote>) -> Result<T, CodecError>,
) -> Result<Option<T>, OdgError> {
    let mut budget = room(r);
    let before = budget.clone();
    let mut notes: Vec<DecodeNote> = Vec::new();
    let out = run(&mut budget, &mut notes);
    // The work the decode did is the file's cost, whatever it ended as.
    let spent = settle(r, &before, &budget);
    let out = match out {
        Ok(out) => out,
        Err(e) => {
            spent?;
            let why = refusal(r, e)?;
            r.warn(class, || format!("{what} is damaged ({why}), and is left out"));
            return Ok(None);
        }
    };
    spent?;
    for note in notes {
        match note {
            DecodeNote::PictureLost { .. } => {
                r.warn("diacraft_picture_lost", || "a picture of a master in DiaCraft's document file has no bytes, and is not shown".to_owned());
            }
            DecodeNote::Unknown { .. } => r.warn_once("diacraft_version", || {
                "DiaCraft's document file holds names this build does not know: they are left out where no slot keeps them".to_owned()
            }),
            DecodeNote::ThemeLost { .. } | DecodeNote::PartLost { .. } => {}
        }
    }
    Ok(Some(out))
}

/// A `master` element read as a master with its body, pictures from `pictures`. The shapes and cells it holds are counted against the document's, after the items and the
/// bytes it cost were charged. `None` for a master the codec found damaged.
pub(crate) fn read_master(r: &mut Reader<'_>, el: &mut El, pictures: &Pictures) -> Result<Option<Arc<Master>>, OdgError> {
    declare_namespace(r, el)?;
    let el: &El = el;
    let Some(master) = decode_in(r, "master", |budget, notes| decode_master(el, pictures, budget, notes))? else { return Ok(None) };
    let master = Arc::new(master);
    let figures = crate::figures::of_masters([&master]);
    r.count_shapes(usize::try_from(figures.shapes).unwrap_or(usize::MAX))?;
    r.count_cells(usize::try_from(figures.cells).unwrap_or(usize::MAX))?;
    Ok(Some(master))
}

/// The attribute that declares DiaCraft's namespace on `master` under the prefix it is written with, when it has none: `None` when it declares it (the codec's own master
/// element does).
pub(crate) fn missing_declaration(master: &El) -> Option<String> {
    let declaration = match master.name.split_once(':') {
        Some((prefix, _)) => format!("xmlns:{prefix}"),
        None => "xmlns".to_owned(),
    };
    (!master.attrs.iter().any(|(k, _)| *k == declaration)).then_some(declaration)
}

/// Gives `master` the declaration of DiaCraft's namespace when it has none, **in place and charged first**. A master reads as the root of a part of the codec, which declares the
/// namespace itself; a file whose root declares it for its children (the way a hand-made file does) reads the same. This is done for the master being read and for no other,
/// when it is reached (a pass over every master of the file, made before any was charged, took 8.4 seconds and 1.6 GB for 3.9 million empty ones), and
/// with no copy of the master's subtree (a copy of it was a second tree that no charge paid for): it is one attribute, an item for its pair and the bytes of its two strings.
fn declare_namespace(r: &mut Reader<'_>, master: &mut El) -> Result<(), OdgError> {
    let Some(declaration) = missing_declaration(master) else { return Ok(()) };
    r.take_items(2)?;
    r.take_bytes(declaration.len().saturating_add(super::names::URN.len()))?;
    master.attrs.push((declaration, super::names::URN.to_owned()));
    Ok(())
}

/// A `marker` element of an entry (item 4): how many member shapes come before the marker, and the marker, pictures from `pictures`. **The document file
/// never adds a shape that the markup has no element for**: one whose `at` is not such a number, whose child is not a `shape` the codec reads, or whose shape is not deleted is left out with
/// `diacraft_marker_unread`. The decode is charged to the reader, and the shapes and cells of the marker are counted against the document's.
pub(crate) fn read_marker(r: &mut Reader<'_>, el: &El, sc: &Sc, pictures: &Pictures) -> Result<Option<(u32, Arc<Shape>)>, OdgError> {
    r.saw_element();
    r.take_items(1 + el.attrs.len())?;
    let at = el.attr("at").and_then(canonical_u32);
    let child = el.elements().next().filter(|child| sc.enter(child).is(child, "shape"));
    let unread = |r: &mut Reader<'_>| {
        r.warn("diacraft_marker_unread", || "a deleted-member marker in DiaCraft's document file does not read, and is left out".to_owned());
    };
    let (Some(at), Some(child)) = (at, child) else {
        unread(r);
        return Ok(None);
    };
    let what = "a deleted-member marker in DiaCraft's document file";
    let Some(shape) = decode_with(r, ("diacraft_marker_unread", what), |budget, notes| decode_shape(child, pictures, budget, notes))? else {
        return Ok(None);
    };
    if !shape.del {
        unread(r);
        return Ok(None);
    }
    let shape = Arc::new(shape);
    count_shape(r, &shape)?;
    Ok(Some((at, shape)))
}

/// Counts a shape read from DiaCraft's data, and what is under it, against the document's shapes and cells.
pub(crate) fn count_shape(r: &mut Reader<'_>, shape: &Arc<Shape>) -> Result<(), OdgError> {
    let figures = crate::figures::of_shapes([shape]);
    r.count_shapes(usize::try_from(figures.shapes).unwrap_or(usize::MAX))?;
    r.count_cells(usize::try_from(figures.cells).unwrap_or(usize::MAX))
}

/// A `sheet` element read as a sheet, as an entry of the file holds one. Its cells are counted against the document's. `None` for a sheet the codec found damaged.
pub(crate) fn read_sheet(r: &mut Reader<'_>, el: &El) -> Result<Option<Sheet>, OdgError> {
    let Some(sheet) = decode_in(r, "sheet", |budget, notes| decode_sheet(el, &NoBlobs, budget, notes))? else { return Ok(None) };
    r.count_cells(usize::try_from(crate::figures::of_sheet(&sheet).cells).unwrap_or(usize::MAX))?;
    Ok(Some(sheet))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/body/tests.rs"]
mod tests;
