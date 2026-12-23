//! The blobs that kept content names: a newer version may write an attribute or an element this version does not know that names a blob by `blob`, and the save keeps it.
//!
//! Content this version keeps without reading it (5.3) is written back where it stood, with the number it names. A blob that only such content names is fetched when the
//! content is read, as a picture is, and held with the drawing as a package part of format `native` that says the number ([`Part::of_kept_blob`]); the write numbers its
//! own blobs around it. A blob that no record lists names nothing to keep, and one whose bytes are lost is a lost picture, counted as one.

use diacraft_doc::{Part, RawElement, RawNode, local_name};

use super::decode::Dec;
use super::escape::base64_string;
use super::{BlobId, CodecError, blob_path};

/// The bytes the part of a kept blob costs beside its bytes: the part's strings, its manifest and its place in the document's list.
const KEPT_BLOB_BYTES: u64 = 512;

impl Dec<'_> {
    /// Holds the blobs that the unknown attributes `pairs` of one object name (what `native_attrs` keeps, as written).
    pub(super) fn hold_named_by_attrs(&mut self, pairs: &[(String, String)]) -> Result<(), CodecError> {
        for (key, value) in pairs {
            if let Some(id) = number_of_attr(key, value) {
                self.hold_blob(id)?;
            }
        }
        Ok(())
    }

    /// Holds the blobs that the unknown element `root`, as it is kept, names.
    pub(super) fn hold_named_by_element(&mut self, root: &RawElement) -> Result<(), CodecError> {
        for id in blobs_named_by(root) {
            self.hold_blob(id)?;
        }
        Ok(())
    }

    /// Fetches blob `id` for the content that names it, once. A fragment has no records and holds none; a number no record lists names nothing here.
    fn hold_blob(&mut self, id: u32) -> Result<(), CodecError> {
        if self.kept_blobs.contains_key(&id) {
            return Ok(());
        }
        let Some(media_type) = self.records.as_ref().and_then(|records| records.get(&id)).map(|record| record.media_type.clone()) else {
            return Ok(());
        };
        match self.blob(id)? {
            Some(bytes) => {
                self.budget.charge_items(1)?;
                self.budget.charge_bytes(KEPT_BLOB_BYTES)?;
                self.kept_blobs.insert(id, (media_type, bytes));
            }
            None => self.lost_picture(id)?,
        }
        Ok(())
    }

    /// The parts that hold the blobs kept content named, by number, **except those the document already holds** (`have` says whether a number is held): a document written by
    /// this crate lists each as a package part, which was read as one.
    pub(super) fn kept_blob_parts(&mut self, have: impl Fn(u32) -> bool) -> Vec<Part> {
        std::mem::take(&mut self.kept_blobs)
            .into_iter()
            .filter(|(id, _)| !have(*id))
            .map(|(id, (media_type, bytes))| {
                let name = blob_path(BlobId(id), &media_type);
                Part::of_kept_blob(id, &name, &media_type, bytes)
            })
            .collect()
    }
}

/// The number a field named `key` with the text `value` gives a blob, in the two forms an attribute has (3.1): `blob` and `blob-b64`.
fn number_of_attr(key: &str, value: &str) -> Option<u32> {
    match key {
        "blob" => value.parse().ok(),
        "blob-b64" => base64_string(value)?.parse().ok(),
        _ => None,
    }
}

/// The numbers `root` names, in every form of 3.1: an attribute `blob` or `blob-b64` on any element in it, and a child `s` with `n="blob"` (whose text is base64 when
/// it says `b64="1"`). **It reads every element in it whatever it is called**, since what a newer version wrote is not known to this one.
pub(super) fn blobs_named_by(root: &RawElement) -> Vec<u32> {
    let mut named: Vec<u32> = Vec::new();
    let mut stack: Vec<&RawElement> = vec![root];
    while let Some(el) = stack.pop() {
        named.extend(el.attrs.iter().filter_map(|(k, v)| number_of_attr(k, v)));
        if local_name(&el.name) == "s" && el.attrs.get("n") == Some("blob") {
            let text: String = el.children.iter().filter_map(|n| if let RawNode::Text(t) = n { Some(&**t) } else { None }).collect();
            let b64 = matches!(el.attrs.get("b64"), Some("1" | "true"));
            let number: Option<u32> = if b64 { base64_string(&text).and_then(|t| t.parse().ok()) } else { text.parse().ok() };
            named.extend(number);
        }
        stack.extend(el.children.iter().filter_map(|n| if let RawNode::Element(e) = n { Some(e) } else { None }));
    }
    named.sort_unstable();
    named.dedup();
    named
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/kept_blobs/tests.rs"]
mod tests;
