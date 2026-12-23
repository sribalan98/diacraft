//! The objects a VSDX file holds once, as embeddings (the mirror of the `.odg` side).
//!
//! A drawing of an `.odg` (or of a `.diacraft` file made from one) that holds an object frame is written to a VSDX type from the model, and **the object goes in as a real embedding**: the file's
//! `oleObject` part, which the carrier of DiaCraft's data then leaves out of what rides (`diacraft_vsdx::Written::natively`). The drawing keeps the part the embedding was written from (`Object 1`, the
//! `.odg`'s own file of the object), and the file's baseline holds the model's parts. A Save into the file is a splice, which judges what rides by comparing the drawing with the baseline: an *edit*
//! (a shape moved) rewrites DiaCraft's part from the drawing, and **the object's file, which the drawing holds and the file does not carry, would
//! ride along a second time** beside the embedding if the save did not leave it out.
//!
//! * [`without_parts`]: the drawing, and the baseline it is compared with, **as the file holds them**: without the parts of the objects that went natively. The save that wrote the file says which
//!   they were; `OpenFile` keeps the names, and every save into the file leaves them out of what the writer is given, as the model writer left them out of what rides. The drawing keeps the parts: a
//!   `.diacraft` file saved from it holds the object.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Format, SharedVec};

/// Whether `doc` holds a part of the other format with one of these names: the walk that tells a drawing which needs no copy.
fn holds_any(doc: &Document, names: &HashSet<&str>) -> bool {
    doc.parts.iter().any(|part| part.format != Format::Vsdx && names.contains(&*part.name))
}

/// `doc` without the parts of the other format that `names` call, which a VSDX file holds as embeddings (`OpenFile::natively`). `doc` itself, uncopied, when it holds none of them, or when `names` is
/// empty (the file was read from the disk, or wrote no embedding). A copy shares every page and master with `doc`. **Only parts of the other format**: a VSDX part of the same name is the file's own.
pub(crate) fn without_parts<'d>(doc: Cow<'d, Document>, names: &[Arc<str>]) -> Cow<'d, Document> {
    crate::tally::io::natively_looked_for();
    if names.is_empty() {
        return doc;
    }
    let named: HashSet<&str> = names.iter().map(|name| &**name).collect();
    if !holds_any(&doc, &named) {
        return doc;
    }
    let mut copy = doc.into_owned();
    let kept: Vec<_> = copy.parts.iter().filter(|part| part.format == Format::Vsdx || !named.contains(&*part.name)).cloned().collect();
    copy.parts = SharedVec::from_vec(kept);
    Cow::Owned(copy)
}

/// What the file holds natively once a save into it is written: the names the file held before, and the ones this save wrote as embeddings, each once and in the order they were found.
pub(crate) fn union(before: &[Arc<str>], now: &[Arc<str>]) -> Arc<[Arc<str>]> {
    let mut seen: HashSet<&str> = HashSet::new();
    before.iter().chain(now).filter(|name| seen.insert(&***name)).cloned().collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/natively/tests.rs"]
mod tests;
