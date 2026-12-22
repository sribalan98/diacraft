//! What a model carries: the items, and the byte strings they name.

use std::sync::Arc;

use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::model::written_len;

use crate::limits::MAX_SOLUTION_PART_BYTES;
use crate::write::WriteError;

use super::{Blob, PictureItem, PicturePlace, R};

/// The XML items a part may hold with room for the settings beside the items: the container's cap (6 million) less what the settings and the wrapper of a part take.
const MAX_PART_XML_ITEMS: u64 = (diacraft_container::limits::MAX_XML_NODES as u64) - 100_000;

/// What a model carries: the items, and the byte strings they name.
#[derive(Default)]
pub(crate) struct Built {
    /// The items, in the order: the document's, the pages', the masters', the styles', the shapes' of each page and then of each master.
    pub items: Vec<El>,
    /// The byte strings, by the number the fragments name them by.
    pub blobs: Vec<Blob>,
    /// What was left out, in words.
    pub warnings: Vec<String>,
    /// The parts of the macro project that were left out at the caller's choice.
    pub macros_dropped: Vec<String>,
    /// A macro project of the other format rides (a part of one is among the parts that ride).
    pub macros: bool,
    /// Embedded objects ride: a file of an object (an `Object N` entry or folder, its replacement picture, an embedding) is among the parts that ride.
    pub objects: bool,
    /// The picture items.
    pub(super) pictures: Vec<PictureItem>,
    /// The bytes the items will take, as the writer counts them.
    bytes: u64,
    /// The XML items they will be (elements, attributes, texts).
    nodes: u64,
}

impl Built {
    pub(super) fn add(&mut self, item: El) -> R<()> {
        self.bytes = self.bytes.saturating_add(written_len(&item));
        // The part is read by a parser that holds a tree to the items the container allows one: an element, an attribute, a text. A part past them would not read back.
        self.nodes = self.nodes.saturating_add(xml_items(&item));
        if self.nodes > MAX_PART_XML_ITEMS {
            return Err(WriteError::Limit(
                "the data of the other format that this drawing carries has more XML items than a part of a file may hold; save the drawing as a .diacraft file to keep it",
            ));
        }
        // The data of the file is held to what a read of it holds, with the room of the settings beside it.
        if self.bytes > MAX_SOLUTION_PART_BYTES.saturating_sub(MAX_SOLUTION_PART_BYTES / 16) {
            return Err(WriteError::Limit(
                "the data of the other format that this drawing carries is larger than the 64 MiB DiaCraft reads from a VSDX file; save the drawing as a .diacraft file to keep it",
            ));
        }
        self.items.push(item);
        Ok(())
    }

    /// Puts the `Id` of the relationship to the part of each blob in the document item's list: `rels[n]` is the `Id` of the relationship to blob `n`. The list is the codec's own (a `blob`
    /// element for each, with its number, media type, size and stamp), and a reader finds the part by the `path` it holds.
    pub(crate) fn name_blobs(&mut self, rels: &[String]) {
        for picture in &self.pictures {
            if let (Some(fragment), Some(rel)) = (picture_fragment(&mut self.items, picture.item), rels.get(picture.blob)) {
                fragment.set_attr("path", rel);
            }
        }
        for fragment in self.items.iter_mut().filter(|i| matches!(i.attr("kind"), Some("document" | "parts"))).flat_map(|item| {
            item.children.iter_mut().filter_map(|n| match n {
                Node::El(e) if e.is("document") => Some(e),
                _ => None,
            })
        }) {
            for record in fragment.children.iter_mut().filter_map(|n| match n {
                Node::El(e) if e.is("blob") => Some(e),
                _ => None,
            }) {
                let id: usize = record.attr("id").and_then(|v| v.parse().ok()).unwrap_or(0);
                let Some(rel) = rels.get(id) else { continue };
                match record.attrs.iter_mut().find(|(k, _)| k == "path") {
                    Some(slot) => slot.1 = rel.clone(),
                    None => record.attrs.push(("path".to_owned(), rel.clone())),
                }
            }
        }
    }
}

impl Built {
    /// Whether the build holds a picture item.
    pub(crate) fn has_pictures(&self) -> bool {
        !self.pictures.is_empty()
    }

    /// Puts in each picture item the name of the part its shape shows the PNG of, as `part_of` says it for the shape and the picture (the name the picture was read
    /// with, which the item holds already, otherwise).
    pub(crate) fn name_pictures(&mut self, part_of: impl Fn(PicturePlace, &Arc<diacraft_doc::Media>) -> Option<String>) {
        for picture in &self.pictures {
            let Some(name) = part_of(picture.place, &picture.media) else { continue };
            if let Some(fragment) = picture_fragment(&mut self.items, picture.item) {
                fragment.set_attr("part", &name);
            }
        }
    }
}

/// How many XML items an element is: itself, each attribute, and each node in it, all the way down. The walk keeps its own stack.
fn xml_items(el: &El) -> u64 {
    let mut total = 0u64;
    let mut stack: Vec<&El> = vec![el];
    while let Some(e) = stack.pop() {
        total = total.saturating_add(1).saturating_add(e.attrs.len() as u64);
        for node in &e.children {
            match node {
                Node::El(child) => stack.push(child),
                _ => total = total.saturating_add(1),
            }
        }
    }
    total
}

/// The `picture` fragment of the item at `at`.
fn picture_fragment(items: &mut [El], at: usize) -> Option<&mut El> {
    items.get_mut(at)?.children.iter_mut().find_map(|n| match n {
        Node::El(e) if e.is("picture") => Some(e),
        _ => None,
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/carry/write/built/tests.rs"]
mod tests;
