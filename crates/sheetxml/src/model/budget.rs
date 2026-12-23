//! What a decode may still spend: each charge is made before what it pays for is stored, and a charge that does not fit is refused as [`CodecError::Limit`].

use diacraft_container::Limits;

use super::cost;
use super::{CodecError, OPEN_BLOB_BYTES, OPEN_DOCUMENT_FREE_ITEMS, OPEN_ELEMENT_ITEMS, OPEN_ITEMS, OPEN_MODEL_BYTES, OPEN_TREE_ITEMS};

/// What a decode may still spend: each charge is made before what it pays for is stored, and a charge that does not fit is refused as
/// [`CodecError::Limit`]. The fields are what is left.
///
/// **What an item and a byte are.** An item is an element, an attribute, a text, comment or instruction node, or a note. A byte is a byte of the model in
/// memory: the text it keeps (a value, a name, a kept text), the objects each element builds (a shape, a cell, a row: [`cost::element_bytes`], measured), and a
/// formula at [`FORMULA_NODE_BYTES`](crate::model::FORMULA_NODE_BYTES) for each node of its parse, the figure the formula crate gives (a tree costs 128 bytes a node). An element that costs one
/// item can build hundreds of bytes (an empty `<shape/>` is 8 bytes of file and 338 of model), which is why an item is not what bounds memory. A blob is
/// charged to `blob_bytes` by the size its record states, before it is fetched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Items left.
    pub items: u64,
    /// Bytes of the model in memory left (text, the objects built, formula trees).
    pub bytes: u64,
    /// Bytes of blobs left.
    pub blob_bytes: u64,
    start: (u64, u64, u64),
    /// Whether the decode shares equal sheets and sections (`share`): on, unless [`Budget::without_sharing`] says otherwise.
    pub(super) sharing: bool,
    /// Bytes of the model's pool that a tree held beside the model takes ([`Budget::reserve_tree`]): a charge is refused when it would leave less than this.
    reserved: u64,
    /// The most `reserved` has been with a tree in it, which [`Budget::headroom`] leaves out of what a drawing may still grow by.
    most_held: u64,
    /// Whether the model may take the room of the blobs' pool that the blobs have not spent ([`Budget::with_lent_blobs`]).
    lend: bool,
    /// The bytes [`Budget::charge_blob`] has taken: what a blob cost, which `blob_bytes` alone does not say once the model may take the room of that pool.
    blobs_taken: u64,
    /// The items of a tree that the tree pool holds without the model's help: [`OPEN_TREE_ITEMS`], or what the limits a caller gave say ([`Budget::for_open`]). A child of a part
    /// read as a stream that has more is held beside the model by what it has beyond this ([`Budget::reserve_child`]).
    tree_items: u64,
    /// The most items one child of a part read as a stream may have, whatever room there is: [`OPEN_ELEMENT_ITEMS`], or the limits' own tree when a caller gave less than a tree.
    pub(super) child_items: u64,
}

impl Budget {
    /// A budget of these amounts: also what [`CodecError::Limit`] names as the most, whatever the fields are changed to afterwards.
    pub fn new(items: u64, bytes: u64, blob_bytes: u64) -> Budget {
        Budget {
            items,
            bytes,
            blob_bytes,
            start: (items, bytes, blob_bytes),
            sharing: true,
            reserved: 0,
            most_held: 0,
            lend: false,
            blobs_taken: 0,
            tree_items: OPEN_TREE_ITEMS,
            child_items: OPEN_ELEMENT_ITEMS,
        }
    }

    /// This budget, for a decode that shares nothing: every sheet and section is built for the shape that has it. For the tests that measure what each kind of
    /// element costs one by one (a thousand equal ones would be one), and for a caller that wants the model as the file spells it.
    #[must_use]
    pub fn without_sharing(mut self) -> Budget {
        self.sharing = false;
        self
    }

    /// This budget, with the model allowed **the room of the blobs' pool that the blobs have not spent**: the model and the blobs together are at most what the two pools are
    /// (the pools are sized as a sum that fits the address space, [`OPEN_WORST_BYTES`](crate::model::OPEN_WORST_BYTES)), the blobs at most their own, and a drawing with no pictures has the whole for its model.
    /// What the model takes of it the blobs do not have. [`Budget::for_open`] is made so.
    #[must_use]
    pub fn with_lent_blobs(mut self) -> Budget {
        self.lend = true;
        self
    }

    /// This budget, with a pool of blobs of at most `bytes` ([`save_check_within`](super::save::save_check_within) asks with a smaller one).
    pub(crate) fn capping_blobs(mut self, bytes: u64) -> Budget {
        self.blob_bytes = self.blob_bytes.min(bytes);
        self.start.2 = self.start.2.min(bytes);
        self
    }

    /// This budget, with `bytes` of the model's room that no charge may take ([`save_check_within`](super::save::save_check_within) leaves a margin of the open's pool so).
    pub(crate) fn holding_back(mut self, bytes: u64) -> Budget {
        self.reserved = self.reserved.saturating_add(bytes);
        self
    }

    /// Whether a decode under this budget shares equal sheets and sections.
    pub(crate) fn shares(&self) -> bool {
        self.sharing
    }

    /// The budget of one open, and of the pre-flight of a save (a save refuses what this would refuse): a labelled choice, no spec states one. **A decode that
    /// passes it stays under [`ADDRESS_SPACE_BYTES`](crate::model::ADDRESS_SPACE_BYTES) with the tree of the part it is reading held beside the model it makes**, which the constants say at compile
    /// time ([`OPEN_WORST_BYTES`](crate::model::OPEN_WORST_BYTES)) and the tests of `model_pools.rs` hold with every pool at its limit at once (a child under `ulimit -v 3000000`).
    ///
    /// * **Items: [`OPEN_ITEMS`]**, 64 million (or the package's bytes over eight, when that is less: each item of a file that says every unit in full takes at least three bytes
    ///   of it, and a file that says a unit once stands for more items than it has bytes, and what it stands for is charged). They are the time of the decode and take no memory: a part's tree is let go before the next is read, and what a tree costs is bounded by
    ///   [`OPEN_TREE_ITEMS`] and [`cost::TREE_ITEM_BYTES`] for the one in hand.
    /// * **Bytes: [`OPEN_MODEL_BYTES`]**, 960 MiB, and the room of the blobs' pool that the blobs have not spent ([`OPEN_POOL_BYTES`](crate::model::OPEN_POOL_BYTES), 1,344 MiB between the two; at most 128 bytes for each byte
    ///   of the package, when that is less): the model in memory, each object
    ///   charged by what it costs, whatever place it is in ([`cost`]: a place that holds one cell costs a leaf of eleven), and a sheet or a section that an
    ///   earlier one equals charged as a reference (`share`), so that the model a file builds is at most this and a file of millions of small elements is
    ///   refused where it would have aborted the process.
    /// * **Blobs: [`OPEN_BLOB_BYTES`]**, 384 MiB (or the package's bytes when that is less).
    ///
    /// The pool of the model, the blobs, the one tree and the two copies of its bytes, and the [`cost::BASE_BYTES`] a process has beside them are
    /// [`OPEN_WORST_BYTES`](crate::model::OPEN_WORST_BYTES) (2,911,096,832 bytes) at their worst, **all of which one file can reach**: a pool is not another's slack. A caller with less memory
    /// (the web build, a small machine) passes smaller limits, and one with more passes a [`Budget::new`] of its own.
    pub fn for_open(limits: &Limits) -> Budget {
        let package = limits.max_package_bytes;
        let mut budget = Budget::new((package / 8).min(OPEN_ITEMS), package.saturating_mul(128).min(OPEN_MODEL_BYTES), package.min(OPEN_BLOB_BYTES))
            .with_lent_blobs();
        budget.tree_items = tree_items_of(limits);
        budget.child_items = child_items_of(limits);
        budget
    }

    /// The most items the next child of a part read as a stream may have: what the pool of one tree holds and what the model's room can hold beside it, at
    /// [`cost::TREE_ITEM_BYTES`] an item, and never more than the child limit ([`OPEN_ELEMENT_ITEMS`]).
    pub fn child_items(&self) -> u64 {
        self.tree_items.saturating_add(self.room() / cost::TREE_ITEM_BYTES).min(self.child_items)
    }

    /// Holds back the room of the tree of a child of a part read as a stream, which the decode holds beside the model while the child is read: the items it has beyond the tree
    /// pool's ([`Budget::for_open`]'s `tree_items`) are taken from the model's pool by [`cost::TREE_ITEM_BYTES`] an item. Refused, in the words of the pool, when they do not fit;
    /// [`Budget::release_tree`] gives them back, as it does for [`Budget::reserve_tree`].
    pub fn reserve_child(&mut self, items: u64) -> Result<u64, CodecError> {
        self.reserve_beyond(items, self.tree_items)
    }

    /// This budget, with the items of a tree that its tree pool holds set to `tree_items` and a child of a part read as a stream limited as `limits` limit a tree (a caller that
    /// sizes its pools from the memory it has, as the package reader does): a child that has more items than the pool is held back from the model's pool by what it has beyond them
    /// ([`Budget::reserve_child`]), and one past [`OPEN_ELEMENT_ITEMS`], or past the tree the limits hold when it is less than a tree of an open, is refused.
    #[must_use]
    pub fn with_tree_pool(mut self, tree_items: u64, limits: &Limits) -> Budget {
        self.tree_items = tree_items;
        self.child_items = child_items_of(limits);
        self
    }

    /// Takes `n` items.
    pub fn charge_items(&mut self, n: u64) -> Result<(), CodecError> {
        self.items = self.items.checked_sub(n).ok_or(CodecError::Limit { what: "items in the drawing", max: self.start.0 })?;
        Ok(())
    }

    /// What the model may still be charged: its own pool and, when the blobs' room is lent, what the blobs have not spent, less what a tree held back takes ([`Budget::reserve_tree`]).
    pub fn room(&self) -> u64 {
        let lent = if self.lend { self.blob_bytes } else { 0 };
        self.bytes.saturating_add(lent).saturating_sub(self.reserved)
    }

    /// **What the drawing that was read may still grow by** before a read of it is refused: [`Budget::room`], with the most that was held back for a tree still left out, since the same
    /// tree is held beside the model while the pages of the grown drawing are read.
    pub fn headroom(&self) -> u64 {
        self.room().saturating_sub(self.most_held.saturating_sub(self.reserved))
    }

    /// Takes text of `len` bytes: **nine eighths of its length, rounded up** ([`cost::text_bytes`]), for the size classes of the app's allocator,
    /// which the bytes alone fall short of. Every name, value, formula, run and kept string the decoder charges by its length is charged so.
    pub(crate) fn charge_text(&mut self, len: usize) -> Result<(), CodecError> {
        self.charge_bytes(cost::text_bytes(len))
    }

    /// Takes `n` bytes of the model: a price the decoder worked out ([`cost`]), or text already charged as `Budget::charge_text` charges it.
    pub fn charge_bytes(&mut self, n: u64) -> Result<(), CodecError> {
        let lent = if self.lend { self.blob_bytes } else { 0 };
        let room = self.bytes.saturating_add(lent);
        match room.checked_sub(n) {
            Some(left) if left >= self.reserved => {}
            _ => return Err(self.bytes_refusal()),
        }
        // The model's own pool first, and then the room the blobs have not spent.
        let own = n.min(self.bytes);
        self.bytes -= own;
        self.blob_bytes -= n - own;
        Ok(())
    }

    /// Holds back the room of a tree of `items` that the caller holds beside the model for as long as the decode runs (the document part's tree): what it has beyond
    /// [`OPEN_DOCUMENT_FREE_ITEMS`] is taken from the pool by [`cost::TREE_ITEM_BYTES`] an item, so that no charge leaves the model and the tree past the pool. Refused, in the words
    /// of the pool, when the tree alone does not fit it. [`Budget::release_tree`] gives it back.
    pub fn reserve_tree(&mut self, items: u64) -> Result<u64, CodecError> {
        self.reserve_beyond(items, OPEN_DOCUMENT_FREE_ITEMS)
    }

    /// Holds back the room of the items of a tree that are more than `free`.
    fn reserve_beyond(&mut self, items: u64, free: u64) -> Result<u64, CodecError> {
        let bytes = items.saturating_sub(free).saturating_mul(cost::TREE_ITEM_BYTES);
        let room = self.bytes.saturating_add(if self.lend { self.blob_bytes } else { 0 });
        if room < self.reserved.saturating_add(bytes) {
            return Err(self.bytes_refusal());
        }
        self.reserved = self.reserved.saturating_add(bytes);
        self.most_held = self.most_held.max(self.reserved);
        Ok(bytes)
    }

    /// Gives back what [`Budget::reserve_tree`] held back, which it returned.
    pub fn release_tree(&mut self, bytes: u64) {
        self.reserved = self.reserved.saturating_sub(bytes);
    }

    /// What a charge that does not fit is refused as: the most the budget was made with, and not what is left of it.
    pub(crate) fn bytes_refusal(&self) -> CodecError {
        // The pool of the model, and the room of the blobs' that it may take when it is lent.
        let lent = if self.lend { self.start.2 } else { 0 };
        CodecError::Limit { what: "bytes of the model in memory", max: self.start.1.saturating_add(lent) }
    }

    /// The bytes of blobs this budget has been charged ([`Budget::charge_blob`]), and not what the model took of the room of that pool: a decode that asks whether a unit
    /// cost a blob compares this, and not `blob_bytes`, which the model's own charges lower once it has spent its own pool.
    pub fn blobs_charged(&self) -> u64 {
        self.blobs_taken
    }

    /// Takes `n` bytes of blobs. **When the model may take the room of this pool** ([`Budget::with_lent_blobs`]), a blob is not charged what the model and a tree held back
    /// ([`Budget::reserve_tree`]) count on: the room that is left of the two pools, less what the blob takes, is at least what the tree holds back. A budget whose pools are apart
    /// keeps them apart, and a tree is held back against the model's alone.
    pub fn charge_blob(&mut self, n: u64) -> Result<(), CodecError> {
        let refused = CodecError::Limit { what: "bytes of pictures and parts in the drawing", max: self.start.2 };
        let left = self.blob_bytes.checked_sub(n).ok_or_else(|| refused.clone())?;
        if self.lend && self.bytes.saturating_add(left) < self.reserved {
            return Err(refused);
        }
        self.blob_bytes = left;
        self.blobs_taken = self.blobs_taken.saturating_add(n);
        Ok(())
    }
}

/// The items of a tree the tree pool holds at `limits`: what the limits say of one tree, and never more than [`OPEN_TREE_ITEMS`].
fn tree_items_of(limits: &Limits) -> u64 {
    u64::try_from(limits.xml.max_nodes).unwrap_or(u64::MAX).min(OPEN_TREE_ITEMS)
}

/// The most items one child of a part read as a stream may have at `limits`, whatever room there is: [`OPEN_ELEMENT_ITEMS`], or the limits' own tree when a caller that has
/// less than a tree says so (a small machine's limits: a child is no larger than what it holds a tree to).
pub(crate) fn child_items_of(limits: &Limits) -> u64 {
    let tree = u64::try_from(limits.xml.max_nodes).unwrap_or(u64::MAX);
    if tree < OPEN_TREE_ITEMS { tree } else { OPEN_ELEMENT_ITEMS }
}
