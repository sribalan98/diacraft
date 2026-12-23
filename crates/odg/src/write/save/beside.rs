//! What a save holds beside the models, from sizes the archive states and the index holds, never from the reader's per-item figures alone (a file of 250 shapes with a 1 MB attribute each, 189 MB and 16.6 million items, passed an estimate of items and nodes and aborted the process at 2.75 GB in the edit, which holds the part several times over).

use crate::index::{ReadCost, ShapeIndex};
use crate::package::Opened;
use crate::write::WALK_BYTES;

/// What a save holds beside the models, from sizes the archive states and the index holds, never from the reader's per-item figures alone
/// (a file of 250 shapes with a 1 MB attribute each, 189 MB and 16.6 million items, passed an estimate of items and nodes and
/// aborted the process at 2.75 GB in the edit, which holds the part several times over).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::write) struct Beside {
    /// The original's bytes, which the caller holds, and the same again for the package made, which is at most that and the edit.
    pub(in crate::write) file: u64,
    /// The largest part a save inflates (`content.xml`, `styles.xml` or `meta.xml`), by the size the archive states for it: the tree holds the
    /// text of a part that holds it, and the edit holds the part five times (inflated, scanned, the splice's output, the part replaced and the
    /// buffer it is deflated into).
    pub(in crate::write) part: u64,
    /// Shape elements the index holds, over all pages.
    pub(in crate::write) shapes: u64,
    /// What the caller's model has grown by since the read that made it (cells, shapes and text), counted from the model itself.
    pub(in crate::write) grown: u64,
}

impl Beside {
    pub(in crate::write) fn of(bytes: &[u8], opened: &Opened<'_>, index: &ShapeIndex, grown: u64) -> Beside {
        let part = opened
            .archive
            .entries()
            .iter()
            .filter(|e| !e.folder && matches!(e.name.as_str(), "content.xml" | "styles.xml" | "meta.xml"))
            .map(|e| e.size)
            .max()
            .unwrap_or(0);
        let shapes = (0..index.pages()).filter_map(|at| index.page(at)).map(|p| u64::from(p.elements())).sum();
        Beside { file: bytes.len() as u64, part, shapes, grown }
    }

    /// What a save of a flat document holds beside the models: the document is the one part, which the tree holds the text of and the edit holds again.
    pub(in crate::write) fn flat(bytes: &[u8], index: &ShapeIndex, grown: u64) -> Beside {
        let shapes = (0..index.pages()).filter_map(|at| index.page(at)).map(|p| u64::from(p.elements())).sum();
        Beside { file: bytes.len() as u64, part: bytes.len() as u64, shapes, grown }
    }

    /// What a save holds at its peak: **the read of the file again** (the caller's model and the one read, what that read holds beside it, the
    /// file, the text in the tree, and the walks), **and on top of it the edit**: the part twice (inflated, and spliced), and the package made
    /// twice (the parts deflated, and the package put together). The two are added and never taken as the larger of the two, because what the
    /// read frees is not given back to the system: the second model's small allocations stay in the process's heap (measured: after the second
    /// read of the input was dropped the resident size was the same to the kibibyte, and the edit's buffers, each one its own mapping,
    /// came on top: a peak of 2.71 GB resident and 2.98 GB mapped, where the larger of the two would have said 2.52).
    pub(in crate::write) fn holds(&self, cost: &ReadCost) -> u64 {
        let walks = self.shapes.saturating_mul(WALK_BYTES);
        let reading = cost.save_bytes().saturating_add(self.file).saturating_add(self.part).saturating_add(walks);
        let editing = self.part.saturating_mul(2).saturating_add(self.file.saturating_mul(2));
        // The growth is in the caller's model only: the model read again is the file's.
        reading.saturating_add(editing).saturating_add(self.grown)
    }
}
