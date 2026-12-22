//! What a read may spend, from [`Limits`](crate::Limits) and the length of the file: each pool is the open's own, shrunk in proportion to the memory that is left.

use diacraft_sheetxml::model::Budget;
use diacraft_sheetxml::model::cost::TREE_ITEM_BYTES;

use super::document_tree_bytes;

/// What a read may spend, from [`Limits`](crate::Limits) and the length of the file: each pool is the open's own, shrunk in proportion to the memory that is left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pools {
    /// The items of the decode, in all: time, no memory.
    pub items: u64,
    /// The items one part's tree may have.
    pub tree_items: u64,
    /// The bytes of an XML part, inflated.
    pub part_bytes: u64,
    /// The bytes of blobs.
    pub blob_bytes: u64,
    /// The bytes of the model in memory.
    pub model_bytes: u64,
}

impl Pools {
    /// What a read holds at the most beside the file and its directory: the four pools and the document part's tree up to what no pool counts. **It is never more than the memory
    /// the pools were made from**, less the file and the directory ([`pools`](super::pools) takes the tree out of the room before it shares out the rest).
    #[cfg_attr(not(any(test, feature = "test-support", kani)), expect(dead_code, reason = "the test-support helper `read_peak` reads it"))]
    pub(crate) fn held_bytes(&self) -> u64 {
        self.tree_items
            .saturating_mul(TREE_ITEM_BYTES)
            .saturating_add(self.part_bytes.saturating_mul(2))
            .saturating_add(self.blob_bytes)
            .saturating_add(self.model_bytes)
            .saturating_add(document_tree_bytes(self.tree_items))
    }

    /// The budget the decode of a package is charged to: the pools of the read, **with the model allowed the room of the blobs' pool that the blobs have not spent** (as an open's is,
    /// [`Budget::for_open`]: the two pools are sized as a sum that fits, and the model of a drawing with no pictures may have both), and with the items a child of a page or a master
    /// part may have beyond the tree pool's held back from the model's pool while the child is held.
    pub(crate) fn budget(&self, container: &diacraft_container::Limits) -> Budget {
        Budget::new(self.items, self.model_bytes, self.blob_bytes).with_lent_blobs().with_tree_pool(self.tree_items, container)
    }
}
