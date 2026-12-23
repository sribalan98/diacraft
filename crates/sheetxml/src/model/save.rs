//! The save's pre-flight: **no file is written that an open refuses**, as a drawing its own program cannot open is lost work.
//!
//! Before anything is written, the save makes the checks an open will make, with the open's [`Limits`] and [`Budget::for_open`]: each part as
//! written is within `max_part_bytes` ([`written_len`] counts the bytes without making them) and the items and levels the XML reader takes in one
//! tree, and the package within `max_package_bytes` and `max_parts` (a namespace copied onto a thousand kept elements is 0.9 MB of input and
//! 295 MiB written); then the parts are decoded as an open decodes them, each page and master let go as it is read, within the same budget.
//! [`save_parts_owned`] holds the document and one part's tree, as the open does. The document part lists every blob the pages and masters number, so
//! each part is made twice and held once: first to learn the blobs and measure every part against its caps, then, with the document part whole,
//! to check each against the budget in the order an open reads them and hand it over. What a caller adds to the package (content types,
//! relationships, manifest) is its own few bytes.
mod first_pass;
mod save_threads;
mod second_pass;

pub use save_threads::SaveThreads;

use diacraft_container::Limits;
use diacraft_container::limits::XML_DEPTH_CEILING;
use diacraft_container::xml::{El, Node};
use diacraft_doc::Document;

use super::escape::attr_written_total;
use super::weigh::{floor_of, held_bytes_of};
use super::{
    ADDRESS_SPACE_BYTES, BlobSink, BlobSource, Budget, CodecError, EDIT_MODEL_BYTES, FORMAT_PART_ITEMS, MemBlobs, OPEN_BLOB_BYTES, OPEN_MODEL_BYTES,
    OPEN_PART_BYTES, OPEN_TREE_ITEMS, PartLists, SECTION_STREAM_BYTES, open_limits,
};

use first_pass::first_pass;
use second_pass::second_pass;

/// The XML declaration the container's writer starts a part with.
const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n";

/// What a part handed to the caller of [`save_parts_owned`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartRole {
    /// The document part, with the lists of the other parts and of the blobs. Its name is the caller's own.
    Document,
    /// The part of the page whose `ID` this is.
    Page { id: u32 },
    /// The part of the master whose `ID` this is.
    Master { id: u32 },
}

/// A part that [`save_parts_owned`] hands over: what it is, the name the document part lists it under (empty for the document part itself), and its bytes as an XML document
/// (the declaration and the root), which a package stores as they are. The bytes are **given to the caller** and not lent, so that a caller may hold them beyond the call (to
/// compress them on another thread while the next part is made) and is the one who lets them go.
#[derive(Debug)]
pub struct SavedOwned<'a> {
    pub role: PartRole,
    pub name: &'a str,
    pub bytes: Vec<u8>,
    /// What the document part lists (the page and master parts, and each blob), for the document part and for no other: the save has read them from the part it made, so that a
    /// caller that has to know them does not parse the bytes again.
    pub lists: Option<&'a PartLists>,
}

/// **The caps a check of a save is made within**: what a save and the open of its file refuse a drawing past, besides the model's pool, and the bytes of that pool
/// the check leaves over. [`SaveCaps::open`] is the save of this program; a caller that asks with a margin, or a test, makes one smaller. A field larger than the open's own cap
/// changes nothing: a check is never more lenient than the save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveCaps {
    /// Bytes of the open's pool of the model that no charge of the check may take.
    pub held_back: u64,
    /// Bytes of one XML part as written ([`OPEN_PART_BYTES`]).
    pub part_bytes: u64,
    /// Bytes of the parts and the blobs of the package, together ([`OPEN_PACKAGE_BYTES`](super::OPEN_PACKAGE_BYTES)).
    pub package_bytes: u64,
    /// Bytes of the blobs, the pictures and the parts of another format the drawing keeps ([`OPEN_BLOB_BYTES`]).
    pub blob_bytes: u64,
    /// XML items of every part together ([`OPEN_ITEMS`](super::OPEN_ITEMS)).
    pub items: u64,
    /// XML items of one page or master part in all (`FORMAT_PART_ITEMS`).
    pub part_items: u64,
    /// XML items of one child of a page or master part, which is a shape with what it holds ([`OPEN_ELEMENT_ITEMS`](super::OPEN_ELEMENT_ITEMS)).
    pub child_items: u64,
    /// XML items of the document part ([`OPEN_TREE_ITEMS`]).
    pub document_items: u64,
    /// Parts of the package: the document part, the pages, the masters and the blobs.
    pub parts: u64,
}

/// What one save holds its parts and its package to: the open's limits, made no larger by the caps of its check.
struct RunCaps {
    /// The limits of the package and of a part, as the caps make them smaller.
    package: Limits,
    /// XML items of every part together.
    items: u64,
    /// Bytes of one part as written.
    part_bytes: u64,
    /// The words and the figure a part past `part_bytes` is refused with.
    part_error: (&'static str, u64),
    /// XML items of the document part.
    document_items: u64,
    /// XML items of one child of a page or master part, by the caps alone.
    child_items: u64,
    /// XML items of one page or master part in all.
    part_items: u64,
}

/// What the first pass makes of one part: its items, and its bytes or why they are not (so that the order of the refusals is the single-threaded one: the items of a part are counted before its bytes are).
type Made = Result<(u64, Result<Vec<u8>, CodecError>), CodecError>;

impl SaveCaps {
    /// The caps of a save of this program: the figures of an open ([`open_limits`], [`Budget::for_open`]).
    pub fn open() -> SaveCaps {
        let limits = open_limits();
        SaveCaps {
            held_back: 0,
            part_bytes: part_cap(&limits),
            package_bytes: limits.max_package_bytes,
            blob_bytes: OPEN_BLOB_BYTES,
            items: Budget::for_open(&limits).items,
            part_items: FORMAT_PART_ITEMS,
            child_items: super::OPEN_ELEMENT_ITEMS,
            document_items: OPEN_TREE_ITEMS,
            parts: u64::try_from(limits.max_parts).unwrap_or(u64::MAX),
        }
    }
}

fn limit(what: &'static str, max: u64) -> CodecError {
    CodecError::Limit { what, max }
}

/// How many bytes `text` is as the container's writer spells it in text: `&` is `&amp;`, `<` is `&lt;`, `>` is `&gt;`, a carriage return is `&#13;`.
fn text_len(text: &str) -> u64 {
    text.chars()
        .map(|c| match c {
            '&' => 5,
            '<' => 4,
            '>' => 4,
            '\r' => 5,
            other => other.len_utf8() as u64,
        })
        .sum()
}

/// How many bytes `root` is as a part: what [`diacraft_container::xml::to_bytes`] makes of it with its declaration, counted and not made, exactly. A tree the
/// writer would refuse (a name that is no XML name, a character XML forbids) is counted as it would have been written, and is the writer's to refuse. Saturating.
pub fn written_len(root: &El) -> u64 {
    let mut total = DECLARATION.len() as u64;
    let mut add = |n: u64| total = total.saturating_add(n);
    // (element, index of the next child to count)
    let mut stack: Vec<(&El, usize)> = Vec::new();
    let open = |add: &mut dyn FnMut(u64), e: &El| {
        // `<name`, each ` name="value"`, and `/>` or `>`.
        add(1 + e.name.len() as u64);
        for (k, v) in &e.attrs {
            add(1 + k.len() as u64 + 2 + attr_written_total(v) + 1);
        }
        add(if e.children.is_empty() { 2 } else { 1 });
    };
    open(&mut add, root);
    stack.push((root, 0));
    while let Some((el, at)) = stack.pop() {
        let Some(node) = el.children.get(at) else {
            if !el.children.is_empty() {
                add(2 + el.name.len() as u64 + 1);
            }
            continue;
        };
        stack.push((el, at + 1));
        match node {
            Node::El(child) => {
                open(&mut add, child);
                stack.push((child, 0));
            }
            Node::Text(t) => add(text_len(t)),
            Node::CData(c) => {
                if c.contains('\r') {
                    add(text_len(c));
                } else {
                    // `<![CDATA[`, the text with each `]]>` split into `]]]]><![CDATA[>`, and `]]>`.
                    add(9 + c.len() as u64 + 12 * c.matches("]]>").count() as u64 + 3);
                }
            }
            Node::Comment(c) => add(4 + c.len() as u64 + 3),
            Node::Pi { target, data } => add(2 + target.len() as u64 + if data.is_empty() { 0 } else { 1 + data.len() as u64 } + 2),
        }
    }
    total
}

/// The items of a tree as the XML reader counts them (each element, attribute, text, comment and instruction), and its depth, the root being level 1.
pub(super) fn items_and_depth(root: &El) -> (u64, usize) {
    let (mut n, mut deepest) = (0u64, 0usize);
    let mut stack = vec![(root, 1usize)];
    while let Some((e, depth)) = stack.pop() {
        deepest = deepest.max(depth);
        n = n.saturating_add(1).saturating_add(e.attrs.len() as u64);
        for c in &e.children {
            match c {
                Node::El(c) => stack.push((c, depth.saturating_add(1))),
                _ => n = n.saturating_add(1),
            }
        }
    }
    (n, deepest)
}

/// **The floor of what an open is charged** for the file a save writes of `doc`: every page, master, style, shape, cell, row and section charged what the open charges its
/// element, the maps of cells their nodes, and the characters of the cells' values, units, errors and formulas and of the text's parts, and none of the other text,
/// attributes and kept content that the open charges besides. **A unit that the file says once is counted once**: an allocation that more than one place holds (a shape, a
/// sheet, a section, a row, a text and a string), and **equal sheets and sections that the model holds apart**, which the encoder writes once with a name and a `same` for each
/// repeat, so that the open is charged a reference for each. **An empty sheet is not counted**: it has no element in a file. This is not what the model holds in memory, which counts the copies and is what a save and an
/// edit are held to ([`held_bytes_of`]).
pub fn held_bytes(doc: &Document) -> u64 {
    floor_of(doc)
}

/// What a save holds a drawing's model to, as it is held ([`held_bytes_of`]): what an edit may leave of one ([`EDIT_MODEL_BYTES`], 1.5 GiB at the limits of an open: the pool
/// of the model is 960 MiB and the figure is 1.6 times it), and in proportion to the pool the limits give. **A drawing is saved when the model it holds is more than
/// an open takes, as long as what is written of it is not**: a reader that shares nothing makes a model of 1.2 GB of units that are equal in pairs, and the open of the
/// file that says them in full shares what is equal ([`Budget::for_open`]), so that what refuses it is the check of the second pass and not this count.
fn held_most(limits: &Limits) -> u64 {
    // In proportion to the pool the limits give: the figure of an edit at the pool of an open ([`EDIT_MODEL_BYTES`] at [`OPEN_MODEL_BYTES`]).
    let scaled = u128::from(Budget::for_open(limits).bytes) * u128::from(EDIT_MODEL_BYTES) / u128::from(OPEN_MODEL_BYTES);
    u64::try_from(scaled).unwrap_or(u64::MAX)
}

/// The items a tree of a part may have **while a model of `held` bytes is held beside it**: what is left of the address space, with a twentieth to spare, once the
/// model, the tables of the check's streams, the strings of the tree (a part's bytes), the blobs and what a process has are held (`SAVE_WORST_BYTES` is this sum at the
/// figure of an open's pool), at [`TREE_ITEM_BYTES`](super::cost::TREE_ITEM_BYTES) an item, and never more than the items of an open. This is what makes the peak of a
/// save a sum that holds by arithmetic: the model it holds and the tree it makes together are no more than the address space less its twentieth, whatever the model.
pub fn save_tree_items(held: u64) -> u64 {
    save_room_items(held).min(OPEN_TREE_ITEMS)
}

/// The most items one child of a part made as a stream may have in a save while `held` bytes of model are held, at the limits of an open: the room of the address space
/// (`save_room_items`) and the child limit ([`super::OPEN_ELEMENT_ITEMS`]). A caller that makes the package beside the codec holds its memory back for this tree.
pub fn save_child_items(held: u64) -> u64 {
    save_room_items(held).min(super::OPEN_ELEMENT_ITEMS)
}

/// The items of a tree that the address space has room for in a save while `held` bytes of model are held, whatever a tree of an open is ([`save_tree_items`] is this, held to
/// [`OPEN_TREE_ITEMS`]): what a child of a part made as a stream may have, up to the child limit ([`super::OPEN_ELEMENT_ITEMS`]).
pub(crate) fn save_room_items(held: u64) -> u64 {
    let room = (ADDRESS_SPACE_BYTES - ADDRESS_SPACE_BYTES / 20)
        .saturating_sub(held)
        .saturating_sub(SECTION_STREAM_BYTES)
        .saturating_sub(OPEN_PART_BYTES)
        .saturating_sub(OPEN_BLOB_BYTES)
        .saturating_sub(super::cost::BASE_BYTES);
    room / super::cost::TREE_ITEM_BYTES
}

/// Refuses, in words, a drawing whose model, as it is held, is more than a save holds ([`held_most`]): before any part is made, so that a model too large to hold beside the
/// tree of a part is refused before any tree is. It is a guard of **memory**: equal units that the model holds apart count each ([`held_bytes_of`], and not the floor of
/// [`held_bytes`]), though the file would say them once. It allocates nothing but the addresses of what is shared. Gives what the model holds, which the items of the trees
/// are derived from ([`save_tree_items`]).
fn check_held(doc: &Document, limits: &Limits) -> Result<u64, CodecError> {
    let most = held_most(limits);
    let held = held_bytes_of([doc], most);
    floor_within(held, most)?;
    Ok(held)
}

/// The items a part may have in a save of a drawing that holds `held` bytes of model at `limits`: what the reader takes, and what the save has room for beside the model.
fn part_items_for(limits: &Limits, held: u64) -> u64 {
    u64::try_from(limits.xml.max_nodes).unwrap_or(u64::MAX).min(save_tree_items(held))
}

/// Whether a floor of `floor` bytes is within `most`: as many is enough, and one more is refused.
fn floor_within(floor: u64, most: u64) -> Result<(), CodecError> {
    if floor > most { Err(limit("bytes of the model in memory", most)) } else { Ok(()) }
}

/// Whether `total` items are within `most`: as many is enough, and one more is refused.
fn items_within(total: u64, most: u64) -> Result<(), CodecError> {
    if total > most { Err(limit("items in the drawing", most)) } else { Ok(()) }
}

/// The most bytes an XML part may be as written: what the limits say of an entry, and never more than [`OPEN_PART_BYTES`].
fn part_cap(limits: &Limits) -> u64 {
    limits.max_part_bytes.min(OPEN_PART_BYTES)
}

/// The levels of nested elements an open at `limits` reads: the reader refuses an element past `max_depth` levels, and never reads past the container's ceiling whatever
/// the limit says.
fn deepest_read(limits: &Limits) -> usize {
    limits.xml.max_depth.min(XML_DEPTH_CEILING)
}

/// What one part must be for an open at `limits` to read it: within the part cap as written, the items of one tree, and the levels the reader reads. Gives the
/// bytes of the part as written.
fn check_part(part: &El, limits: &Limits) -> Result<u64, CodecError> {
    let bytes = written_len(part);
    // An XML part is held to what the budget is sized for, whatever the limits say of an entry: the bytes of a part are held beside the tree that is made of them.
    let most = part_cap(limits);
    if bytes > most {
        return Err(limit("bytes in one part as written", most));
    }
    let (items, depth) = items_and_depth(part);
    if items > u64::try_from(limits.xml.max_nodes).unwrap_or(u64::MAX) {
        return Err(limit("items in one part", u64::try_from(limits.xml.max_nodes).unwrap_or(u64::MAX)));
    }
    let deepest_read = deepest_read(limits);
    if depth > deepest_read {
        return Err(limit("levels of nested elements in one part", u64::try_from(deepest_read).unwrap_or(u64::MAX)));
    }
    Ok(bytes)
}

/// The package: the parts' bytes and the blobs within `max_package_bytes`, and the parts and blobs within `max_parts`.
fn check_package(parts_bytes: u64, parts: usize, blob_sizes: impl Iterator<Item = u64>, blobs: usize, limits: &Limits) -> Result<(), CodecError> {
    let package = blob_sizes.fold(parts_bytes, u64::saturating_add);
    if package > limits.max_package_bytes {
        return Err(limit("bytes in the package as written", limits.max_package_bytes));
    }
    if parts.saturating_add(blobs) > limits.max_parts {
        return Err(limit("parts in the package", u64::try_from(limits.max_parts).unwrap_or(u64::MAX)));
    }
    Ok(())
}

/// The bytes that a part with `shapes` shapes at its top is expected to be, which is what a part made on a thread is charged and held to: a shape of a diagram is some 1.6 KB, and this is
/// two and a half times that. A part that is more is made again by the thread that hands the parts over, as a single thread makes it.
fn expected_bytes(shapes: usize) -> u64 {
    u64::try_from(shapes).unwrap_or(u64::MAX).saturating_mul(4096).max(256 * 1024)
}

/// What one child of the root of a part may have in a save of `doc` at `limits`: the most the reader takes of one child (a child may be more than a tree: the tree of what it
/// has beyond [`OPEN_TREE_ITEMS`] is held back from the model's pool by the open, and the save's check says what is not afforded, [`Budget::child_items`]) and what the save has
/// room for beside the model it holds ([`save_room_items`]).
fn child_items_for(limits: &Limits, held: u64) -> u64 {
    super::child_items_of(limits).min(save_room_items(held))
}

/// The parts of `doc`, **one at a time**, and only if an open at `limits` would take them: each part is made, checked as an open reads it, given to `emit` as **the bytes of the
/// part, with a page and a master made as a stream of the children of its root**, and let go, so that the save holds the document part's tree, the bytes of the part in hand
/// (at most the part cap) and **one child's tree**, and a page of more than [`OPEN_TREE_ITEMS`] items is saved. The document part comes first, then every page, then every master,
/// the order an open reads them in, and the parts are read by a source that gives its parts as bytes ([`PartSource::page_bytes`](super::PartSource::page_bytes)). The parts
/// are made on more than one thread when `par` allows. `blobs` is both where the byte strings go and where the check finds them; an `emit` that fails ends the save with its error.
///
/// A child of the root (a shape and what it holds, a connect, a sheet, what the page keeps) of more items than the reader takes in one tree is refused in words
/// (`XML items in one element of a part`) **while it is made**, and a part past the bytes a part may be (`bytes in one part as written`) at the child that passes them, in both passes,
/// so that a drawing past a cap of a part or of the package is refused before the first part is handed over. The second pass reads each part's bytes as an open reads them, within
/// the budget of an open, so that **a save that passes is a package an open takes**, and one that the budget refuses is refused at the part that takes it past its pools after the parts
/// before it were handed over (**the parts emitted before an error are not a package**, and the caller discards them).
///
/// **The first pass** makes every page and master to learn the blobs and measure them. With threads the parts are made together, each by a thread with an encoder of its own: a part that
/// uses a blob cannot be numbered out of order, a part that passes a cap (the child's cap is the part's share of it, so that the trees of the parts made together are what one tree is) or
/// the bytes it is expected to be (`expected_bytes`) is not made on a thread, and **each of those is made again, in its place in the order, by the encoder that numbers the blobs**, which
/// is what a single thread does for every part. So the numbers of the blobs, the measures and every refusal are the single-threaded save's. A part that fits is **held** (up to
/// [`SaveThreads::keep`]) and the second pass does not make it again. **The second pass** checks each part as an open reads it, in order and on the one thread, since the budget of an
/// open is spent from one part to the next and a check that did not spend it in that order would not refuse where the open does, and hands the part over. → **what the open of those parts leaves of the pool of the model** ([`save_room_within`]).
pub fn save_parts_owned<B: BlobSink + BlobSource>(
    doc: &Document,
    blobs: &mut B,
    limits: &Limits,
    par: SaveThreads,
    emit: &mut dyn FnMut(SavedOwned<'_>) -> Result<(), CodecError>,
) -> Result<u64, CodecError> {
    let none = SaveCaps {
        held_back: 0,
        part_bytes: u64::MAX,
        package_bytes: u64::MAX,
        blob_bytes: u64::MAX,
        items: u64::MAX,
        part_items: u64::MAX,
        child_items: u64::MAX,
        document_items: u64::MAX,
        parts: u64::MAX,
    };
    save_parts_within(doc, blobs, limits, par, &none, emit)
}

/// **Whether a `.diacraft` save of `doc` at the limits of an open would pass within `caps`** ([`SaveCaps`]): the save's own work ([`save_parts_owned`], with the parts thrown
/// away), so that what a caller is told is what the save and the open of its file will say, and no second copy of their prices. A caller that guards an edit asks with a margin
/// ([`SaveCaps::held_back`]), so that a few edits more do not pass what was checked. It costs a save without the compression. [`CodecError::Limit`] is a drawing past a cap of
/// the package, a part or the budget; any other error is not a matter of size.
pub fn save_check_within(doc: &Document, caps: &SaveCaps) -> Result<(), CodecError> {
    save_room_within(doc, caps).map(drop)
}

/// [`save_check_within`], which says **how many bytes of the pool of the model the drawing leaves over** beside what `caps` hold back: what it may still grow by before the check
/// refuses it. A caller that judges the edits after a check works out from it how far they may go before the next.
pub fn save_room_within(doc: &Document, caps: &SaveCaps) -> Result<u64, CodecError> {
    save_parts_within(doc, &mut MemBlobs::new(), &open_limits(), SaveThreads::ONE, caps, &mut |_| Ok(()))
}

/// [`save_parts_owned`], within `caps`, which a check makes smaller than the save's own ([`save_check_within`]).
fn save_parts_within<B: BlobSink + BlobSource>(
    doc: &Document,
    blobs: &mut B,
    limits: &Limits,
    par: SaveThreads,
    caps: &SaveCaps,
    emit: &mut dyn FnMut(SavedOwned<'_>) -> Result<(), CodecError>,
) -> Result<u64, CodecError> {
    doc.check_limits()?;
    let held = check_held(doc, limits)?;
    let run = save_caps(limits, held, caps);
    let left = first_pass(doc, blobs, limits, held, &run, par)?;
    second_pass(left, &*blobs, limits, caps, emit)
}

/// What a save of a drawing that holds `held` bytes of model is held to at `limits`: the limits of the package and of a part as `caps` make them smaller, and
/// the pools of the open.
fn save_caps(limits: &Limits, held: u64, caps: &SaveCaps) -> RunCaps {
    let package = Limits {
        max_part_bytes: limits.max_part_bytes.min(caps.part_bytes),
        max_package_bytes: limits.max_package_bytes.min(caps.package_bytes),
        max_parts: limits.max_parts.min(usize::try_from(caps.parts).unwrap_or(usize::MAX)),
        ..limits.clone()
    };
    let part_bytes = part_cap(&package);
    RunCaps {
        items: Budget::for_open(limits).items.min(caps.items),
        part_bytes,
        part_error: ("bytes in one part as written", part_bytes),
        document_items: part_items_for(limits, held).min(caps.document_items),
        child_items: caps.child_items,
        part_items: FORMAT_PART_ITEMS.min(caps.part_items),
        package,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/save/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/save/seams.rs"]
pub(crate) mod seams;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/sheetxml/src/model/save/kani_proofs.rs"]
mod kani_proofs;
