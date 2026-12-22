//! The state a read of the package shares between the part source and the blob source: the archive, the cost, the limits of a parse, and the first refusal either of them met (a source cannot return a [`NativeError`], so it keeps it here, and the read returns it in place of the codec's).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::{El, XmlLimits, parse_counted};
use diacraft_container::zip::Archive;
use diacraft_container::{ContainerError, Work};
use diacraft_sheetxml::model::{CodecError, Stamp, stamp_of_bytes};

use crate::decoded::items_of;
use crate::error::NativeError;

use super::room_for;

/// The state a read of the package shares between the part source and the blob source: the archive, the cost, the limits of a parse, and the first refusal
/// either of them met (a source cannot return a [`NativeError`], so it keeps it here, and the read returns it in place of the codec's).
pub(super) struct Package<'a> {
    pub(super) archive: Archive<'a>,
    pub(super) work: Work,
    pub(super) xml: XmlLimits,
    pub(super) part_cap: u64,
    pub(super) parsed_items: u64,
    pub(super) items_cap: u64,
    pub(super) index: HashMap<String, usize>,
    pub(super) failure: Option<NativeError>,
    /// The stamp of the bytes of the document part as they were inflated, taken when it was read (a write compares it with the part it would make, beside the checksum).
    pub(super) document_stamp: Option<Stamp>,
}

impl Package<'_> {
    /// Keeps the first refusal, and gives the codec's own word for it.
    pub(super) fn fail(&mut self, e: NativeError, part: &str) -> CodecError {
        if self.failure.is_none() {
            self.failure = Some(e);
        }
        CodecError::Malformed { part: part.to_owned(), why: "a part the package could not give" }
    }

    /// The tree of the XML part held by the entry named `name`: inflated to its stated size (at most the part cap), parsed at the limits of one tree, and the bytes let
    /// go. **The items of every tree read are summed** and the read stops at the first that passes what an open may read: a drawing of many pages is time, and
    /// each tree is bounded as the budget is, but the sum is what bounds the time.
    pub(super) fn tree(&mut self, name: &str) -> Result<El, NativeError> {
        self.tree_of(name, false)
    }

    /// [`Package::tree`], and `stamped` takes the stamp of the part's bytes first (the document part's).
    pub(super) fn tree_of(&mut self, name: &str, stamped: bool) -> Result<El, NativeError> {
        let index = *self.index.get(name).ok_or_else(|| NativeError::damaged("part_missing"))?;
        let size = self.archive.entries().get(index).map(|e| e.size).ok_or_else(|| NativeError::damaged("part_missing"))?;
        if size > self.part_cap {
            return Err(NativeError::TooLarge("a part of the drawing is larger than the memory of this open leaves room for"));
        }
        let bytes = self.archive.inflate(index, &mut self.work)?;
        if stamped {
            self.document_stamp = Some(stamp_of_bytes(&bytes));
        }
        let parsed = parse_counted(&bytes, &self.xml, &mut self.work);
        drop(bytes);
        let tree = parsed.map_err(|error| ContainerError::Xml { part: name.chars().take(64).collect(), error })?;
        self.parsed_items = self.parsed_items.saturating_add(items_of(&tree));
        if self.parsed_items > self.items_cap {
            return Err(CodecError::Limit { what: "items in the drawing", max: self.items_cap }.into());
        }
        Ok(tree)
    }

    /// The inflated bytes of the XML part held by the entry named `name`, to be read **as a stream of the children of its root** by the codec (no tree of a
    /// page or a master part is made, so that a page of any number of shapes is read, and the items of each child, of the part and of the drawing are bounded by the codec's own
    /// limits and budget). Inflated to its stated size, at most the part cap.
    pub(super) fn bytes(&mut self, name: &str) -> Result<Vec<u8>, NativeError> {
        let index = *self.index.get(name).ok_or_else(|| NativeError::damaged("part_missing"))?;
        let size = self.archive.entries().get(index).map(|e| e.size).ok_or_else(|| NativeError::damaged("part_missing"))?;
        if size > self.part_cap {
            return Err(NativeError::TooLarge("a part of the drawing is larger than the memory of this open leaves room for"));
        }
        Ok(self.archive.inflate(index, &mut self.work)?)
    }

    /// The bytes of the entry at `index`, **made once**: in an allocation of the size the entry states, that [`Archive::inflate_into`] fills. A `Vec` that is converted to an
    /// `Arc<[u8]>` holds the entry twice while it is copied. **The size is bounded before this is called**: the archive checked every entry's size against the ratio, the part cap and
    /// the package total when it was opened (`Archive::read_with`), and the pool was charged for it (the blob records' sum, or `charge_blob` of an unknown part), so no size
    /// an entry states can ask for more than those allow. And **an allocation that cannot be had is a refusal and no abort**: see [`room_for`].
    pub(super) fn inflate_arc(&mut self, index: usize) -> Result<Arc<[u8]>, ContainerError> {
        let size = self.archive.entries().get(index).map(|e| e.size).unwrap_or(0);
        let len = usize::try_from(size).map_err(|_| ContainerError::OutOfMemory { what: "a part of the package".to_owned() })?;
        room_for(len)?;
        // One allocation, of exactly `len` bytes (a run of a known length collected into an `Arc` is made in place), zeroed and then filled.
        let mut bytes: Arc<[u8]> = std::iter::repeat_n(0u8, len).collect();
        let Some(buffer) = Arc::get_mut(&mut bytes) else {
            return Err(ContainerError::ZipCorrupt { detail: "a buffer that was just made is shared".to_owned() });
        };
        self.archive.inflate_into(index, buffer, &mut self.work)?;
        Ok(bytes)
    }
}
