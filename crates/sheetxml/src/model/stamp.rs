//! Stamps: the fingerprint of the model's content, one part at a time (`docs/diacraft-format.md` 3.17), which tells an edited drawing from an
//! unedited one.
//!
//! [`Stamp`] and [`Digest`] are the document crate's (`diacraft_doc::stamp`), shared with the readers and writers: FNV-1a over 64 bits, each field
//! after its length, so that two ways of cutting the same bytes into fields are two stamps. [`content_stamp`] feeds each part the codec makes of a
//! [`Document`], then the blob records by size and the stamp of their bytes, so that a picture replaced by other bytes of the same size is other
//! content and an undo that puts the bytes back is the first again. **The stamp is over the content and not over how a part says it** (3.17, 3.19,
//! 5.5): each `same` is walked as the element it names, without a tree made of it, no `def` is fed, and the cells of each place go in the order of
//! their names, so that a stored stamp stays good for a file that says its units once.

pub use diacraft_doc::stamp::{Digest, Stamp};

use std::collections::HashMap;

use super::blobs::MemBlobs;
use super::encode::Encoder;
use super::stream::{ChildCap, PartSink};
use super::vocab::{at, el};
use super::{Budget, CodecError, PREFIX};
use diacraft_container::limits::MAX_XML_NODES;
use diacraft_container::xml::{El, Node};
use diacraft_doc::Document;

/// The spelling of DiaCraft's namespace that a stamp and a fingerprint are made over. It is part of what a stamp is (5.5 of the format: a later version keeps every stamp
/// already stored), and nothing reads it or writes it as a namespace.
const STAMPED_NAMESPACE: &str = "urn:io.github.one_bit.diacraft:extension";

/// What a [`content_stamp_counted`] cost: the parts it made, the items of the codec's trees summed, and the largest tree held at one time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StampCost {
    /// Parts made: the document, each page and each master.
    pub parts: u64,
    /// The items of those parts' trees, summed (as the XML reader counts them).
    pub items: u64,
    /// The items of the largest part. A part is walked a child of its root at a time, so what is held at one time is one child's tree and no more.
    pub largest_part_items: u64,
}

/// What a page or a master is fed to the digest through: its root's start tag, then each child, **as the part would be written if it said no unit once** (the encoder that
/// feeds it shares nothing, so there is no `def` and no `same` to expand). The walk of a child is [`feed_tree`]'s, and the child is let go before the next is made, so that what is
/// held is one child's tree and not the part's.
struct StampSink<'d, 'b> {
    digest: &'d mut Digest,
    budget: &'b mut Budget,
    fed: u64,
}

impl PartSink for StampSink<'_, '_> {
    fn head(&mut self, root: &El) -> Result<(), CodecError> {
        open(self.digest, root, self.budget, &mut self.fed)
    }

    fn child(&mut self, node: Node) -> Result<(), CodecError> {
        match node {
            Node::El(e) => {
                let items = feed_tree(self.digest, &e, self.budget)?;
                self.fed = self.fed.saturating_add(items);
            }
            Node::Text(t) | Node::CData(t) => {
                self.budget.charge_items(1)?;
                self.fed = self.fed.saturating_add(1);
                self.digest.text("t").text(&t);
            }
            Node::Comment(c) => {
                self.budget.charge_items(1)?;
                self.fed = self.fed.saturating_add(1);
                self.digest.text("c").text(&c);
            }
            Node::Pi { target, data } => {
                self.budget.charge_items(1)?;
                self.fed = self.fed.saturating_add(1);
                self.digest.text("p").text(&target).text(&data);
            }
        }
        Ok(())
    }
}

/// The stamp of a byte string: its length and its bytes, in a digest of their own.
pub fn stamp_of_bytes(bytes: &[u8]) -> Stamp {
    Digest::new("bytes").bytes(bytes).finish()
}

/// The local name of an element of the codec's own.
fn ours(e: &El) -> Option<&str> {
    e.name.strip_prefix(PREFIX).and_then(|rest| rest.strip_prefix(':'))
}

/// Whether `e` is an element of the codec's own that gives itself a name (`def`): a `sheet` or a `Section`.
fn names_itself(e: &El) -> bool {
    matches!(ours(e), Some(el::SHEET | el::SECTION)) && e.attrs.iter().any(|(k, _)| k == at::DEF)
}

/// The element a `same` of the codec's own stands for, if this is a place where one stands and the table has a unit of the kind the place holds: in a `sheet` it
/// stands for a section, and in the document, a style, a page, a master or a shape, for a sheet. A `same` anywhere else is an element like any other, as the decoder
/// reads it.
fn named_by<'a>(parent: &El, e: &El, defs: &HashMap<&'a str, &'a El>) -> Option<&'a El> {
    if ours(e) != Some(el::SAME) {
        return None;
    }
    let want = match ours(parent)? {
        el::SHEET => el::SECTION,
        el::DOCUMENT | el::STYLE | el::PAGE | el::MASTER | el::SHAPE => el::SHEET,
        _ => return None,
    };
    let of = e.attrs.iter().find(|(k, _)| k == at::OF).map(|(_, v)| v.as_str())?;
    let named = defs.get(of).copied()?;
    (ours(named) == Some(want)).then_some(named)
}

/// Feeds the tree `root` into `digest` **as the part would be written if it said no unit once**: every element's name, attributes and children in order, text,
/// comments and instructions by their kind and bytes, each `same` as the element it names (walked again where it stands), and no `def` and no `fp`. The walk keeps its
/// own stack and does not recurse. A name is given **when its element is closed**, as the decoder gives it, so that a `same` names a unit that is complete and no walk
/// of a unit can come to itself: the walk is a tree of what was named before, however a hostile part names. It charges `budget` an item for each element,
/// attribute and node it feeds, before it feeds it, and gives how many that was.
///
/// The trees of this crate's own callers come from an encoder that shares nothing and hold no `def` and no `same`; the expansion keeps the stamp of a file that
/// says each unit once, which `docs/diacraft-format.md` section 5.5 promises (writers outside DiaCraft may make such files).
fn feed_tree(digest: &mut Digest, root: &El, budget: &mut Budget) -> Result<u64, CodecError> {
    let mut fed = 0u64;
    let mut defs: HashMap<&str, &El> = HashMap::new();
    let mut stack: Vec<(&El, usize)> = Vec::new();
    open(digest, root, budget, &mut fed)?;
    stack.push((root, 0));
    while let Some((e, idx)) = stack.pop() {
        let Some(node) = e.children.get(idx) else {
            digest.text("/");
            if names_itself(e)
                && let Some((_, name)) = e.attrs.iter().find(|(k, _)| k == at::DEF)
            {
                defs.entry(name.as_str()).or_insert(e);
            }
            continue;
        };
        stack.push((e, idx.saturating_add(1)));
        match node {
            Node::El(child) => {
                // A `same` is the element it names, fed where it stands; one that names nothing is an element like any other (a part that this codec did not write).
                let shown = named_by(e, child, &defs).unwrap_or(child);
                open(digest, shown, budget, &mut fed)?;
                stack.push((shown, 0));
            }
            Node::Text(t) | Node::CData(t) => {
                budget.charge_items(1)?;
                fed = fed.saturating_add(1);
                digest.text("t").text(t);
            }
            Node::Comment(c) => {
                budget.charge_items(1)?;
                fed = fed.saturating_add(1);
                digest.text("c").text(c);
            }
            Node::Pi { target, data } => {
                budget.charge_items(1)?;
                fed = fed.saturating_add(1);
                digest.text("p").text(target).text(data);
            }
        }
    }
    Ok(fed)
}

/// An element's name, the number of its attributes that are fed (all of them but the `def` and the `fp` of a unit that names itself), and those attributes; charged
/// to `budget` and counted in `fed` as the items of the element and of the attributes it feeds.
fn open(digest: &mut Digest, e: &El, budget: &mut Budget, fed: &mut u64) -> Result<(), CodecError> {
    let skip = names_itself(e);
    let fed_attrs = |k: &str| !(skip && (k == at::DEF || k == at::FP));
    let attrs = e.attrs.iter().filter(|(k, _)| fed_attrs(k)).count();
    let items = 1u64.saturating_add(u64::try_from(attrs).unwrap_or(u64::MAX));
    budget.charge_items(items)?;
    *fed = fed.saturating_add(items);
    digest.text("<").text(&e.name).bytes(&u64::try_from(attrs).unwrap_or(u64::MAX).to_le_bytes());
    for (k, v) in &e.attrs {
        if fed_attrs(k) {
            digest.text(k).text(&as_version_1_0(v));
        }
    }
    Ok(())
}

/// A value as a stamp or a fingerprint feeds it: **the namespace is fed as the writer of version 1.0 wrote it** (5.5 of the format). A value that is the namespace of
/// DiaCraft, or begins with it and a colon (the type of a relationship to a carried part), is fed with [`STAMPED_NAMESPACE`] in its place.
pub(super) fn as_version_1_0(value: &str) -> std::borrow::Cow<'_, str> {
    match value.strip_prefix(diacraft_doc::DIACRAFT_URN) {
        Some(rest) if rest.is_empty() || rest.starts_with(':') => std::borrow::Cow::Owned([STAMPED_NAMESPACE, rest].concat()),
        _ => std::borrow::Cow::Borrowed(value),
    }
}

/// The content stamp of `doc`, and what it cost. See the module documentation. `budget` pays for the items of every element walked and for the bytes
/// of every distinct blob hashed (a blob that many shapes name is hashed once). **A page and a master are made a child of the root at a time**, each child
/// walked and let go, by an encoder that writes every unit in full: what is held is one child's tree, whatever the number of shapes, and the stamp is the one a walk of the
/// whole part, with every unit written in full, gives.
pub fn content_stamp_counted(doc: &Document, budget: &mut Budget) -> Result<(Stamp, StampCost), CodecError> {
    let mut cost = StampCost::default();
    let mut digest = Digest::new("content");
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs).without_sharing().with_cells_by_name();
    enc.check_document(doc)?;
    let mut count = |items: u64| {
        cost.parts = cost.parts.saturating_add(1);
        cost.items = cost.items.saturating_add(items);
        cost.largest_part_items = cost.largest_part_items.max(items);
    };
    let (mut el, _) = enc.document_part(doc)?;
    enc.finish_document(&mut el, doc)?;
    count(feed_tree(&mut digest, &el, budget)?);
    drop(el);
    // The stamp walks a drawing the model holds, a child at a time: a child is held to the items of a tree that a container reads,
    // so that a drawing that a save writes is a drawing that is stamped.
    let items = MAX_XML_NODES as u64;
    let child = ChildCap { items, what: "XML items in one element of a part", max: items, part: u64::MAX };
    for page in &doc.pages {
        let mut sink = StampSink { digest: &mut digest, budget: &mut *budget, fed: 0 };
        enc.page_stream(page, Some(child), &mut sink)?;
        sink.digest.text("/");
        let fed = sink.fed;
        count(fed);
    }
    for master in &doc.masters {
        let mut sink = StampSink { digest: &mut digest, budget: &mut *budget, fed: 0 };
        enc.master_stream(master, Some(child), &mut sink)?;
        sink.digest.text("/");
        let fed = sink.fed;
        count(fed);
    }
    for record in enc.records() {
        budget.charge_blob(record.size)?;
        digest.bytes(&u64::from(record.id.0).to_le_bytes()).text(&record.media_type).bytes(&record.size.to_le_bytes()).text(&record.stamp.text());
    }
    Ok((digest.finish(), cost))
}

/// The content stamp of `doc`: a fingerprint of what the document holds, whatever the file it came from or will go to. See the module
/// documentation.
pub fn content_stamp(doc: &Document, budget: &mut Budget) -> Result<Stamp, CodecError> {
    content_stamp_counted(doc, budget).map(|(stamp, _)| stamp)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/stamp/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/sheetxml/src/model/stamp/kani_k8.rs"]
mod kani_k8;
