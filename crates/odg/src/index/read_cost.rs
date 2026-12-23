//! What the read that made a model cost, in the units a save's memory estimate is made of: a save holds the caller's model while it reads the file again to compare it with, so it must know what the model weighs without reading the file to find out.

/// Bytes of memory the model costs for each item the reader counts: **the reader's own figure** (`read::ITEM_BYTES`, the bytes an item stands for).
/// It is the engine's hold of an open drawing in the process's ledger ([`ReadCost::model_bytes`]) and, twice over, the save's memory gate ([`ReadCost::save_bytes`]).
/// It was 54, the most a kind was measured at by the growth of the process's resident size (40 to 54), which misses a vector's room that nothing has touched.
/// Counted (`integration-tests/crates/odg/it/read/memory_counted.rs`, what the model and its index keep, byte by byte and allocation by allocation), by the law the
/// memory tests hold a model to (its bytes, an eighth of them and 24 for each allocation), a connector needed 64.1 bytes an item and a common style
/// 63.9, and the kinds the reader charged too few items for more (a user-defined field 105, a package entry 95, an empty page 88, a paragraph with a span 79, a
/// kept element with one in it 70) until the reader charged them what they keep (`read::cost::priced`): at 64 every kind measured is covered.
pub const ITEM_BYTES: u64 = 64;

/// Bytes of memory an estimate counts for each item (element, attribute or text) of a parsed tree. Measured on 2026-11-08 as the peak of a whole read, 0.85 GB, over the 4,000,000 items of
/// the larger of its trees (elements with one attribute each), so the parts' bytes and the program are in it. It errs high: a tree alone costs 104 to 136 bytes an item, by the kind
/// of its nodes (measured on 2026-12-22, the test profile; `limits.rs`).
pub const TREE_NODE_BYTES: u64 = 210;

/// What the read that made a model cost, in the units a save's memory estimate is made of: a save holds the
/// caller's model while it reads the file again to compare it with, so it must know what the model weighs without reading the file to find
/// out. The reader sets it on the index it gives, and a save carries it to the index it gives. It is an estimate, in bytes of the memory a
/// read holds ([`ReadCost::model_bytes`] kept, [`ReadCost::transient_bytes`] while it reads), and no more than that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadCost {
    /// Items the model holds ([`crate::ReadWork::items`]).
    pub items: u64,
    /// Bytes of pictures the model holds.
    pub media_bytes: u64,
    /// Items of all the trees the read parsed, summed as far as the read's counts say (elements, attributes and events), and held to the reader's cap on one tree. A read holds
    /// one tree at a time, so where a file has more than one tree of size this is more than its largest: two trees of half the cap give the cap.
    pub tree_nodes: u64,
    /// Bytes of the package the read inflated.
    pub inflated_bytes: u64,
    /// What the model the read made held when it was made, counted from the model itself ([`crate::figures`]): a save counts the model it is
    /// given the same way, and what it has grown by since is charged before the file is read again.
    pub figures: crate::figures::Figures,
    /// Items of [`ReadCost::items`] that the children of the pages and of the master pages cost, and that go with them ([`crate::ReadWork::shape_items`]).
    pub shape_items: u64,
    /// The most of those that one child of a page cost: a top-level shape, a group with all its members ([`crate::ReadWork::largest_shape_items`]).
    pub largest_shape_items: u64,
    /// What the model held that `shape_items` and `largest_shape_items` were counted for: where [`ReadCost::figures`] says another, the drawing has changed and they are not known.
    pub shape_figures: crate::figures::Figures,
}

impl ReadCost {
    /// What the model keeps: its items and its pictures.
    pub fn model_bytes(&self) -> u64 {
        self.items.saturating_mul(ITEM_BYTES).saturating_add(self.media_bytes)
    }

    /// What a read holds beside the model while it runs: the tree it parses and the parts it inflated.
    pub fn transient_bytes(&self) -> u64 {
        self.tree_nodes.saturating_mul(TREE_NODE_BYTES).saturating_add(self.inflated_bytes)
    }

    /// The peak of a save: the caller's model, the model of the file read again, and what that read holds beside it.
    pub fn save_bytes(&self) -> u64 {
        self.model_bytes().saturating_mul(2).saturating_add(self.transient_bytes())
    }

    /// What a read of the file's package data holds at the most ([`crate::read_package_data`]): what every read holds beside the model ([`ReadCost::transient_bytes`]), the pictures once, whose
    /// bytes are the package's until the read ends, and the model without its shapes but for the largest top-level one.
    ///
    /// **The shapes' part is measured, and not worked out from the figures.** The figures count style sheets, masters and pages in one number, and a section that shapes share once for each of them
    /// where the read charged it once, so that taking them off the items could take off what is held. The read counts what each child of a page cost instead, less what it holds for the shapes to come
    /// ([`crate::ReadWork::shape_items`]), and the largest of them ([`crate::ReadWork::largest_shape_items`]): what is held of the shapes at any time is at the most that one, however large a group it is.
    ///
    /// Everything else counts as held, the page sheets, the masters and the records of glue formulas among it, some of which such a read lets go of too. A cost whose figures are not those of the model
    /// that was read (a save carries the cost of the file before it, and counts the drawing anew) says nothing of the largest shape there is now, so every item counts as held.
    pub fn package_data_bytes(&self) -> u64 {
        let let_go = if self.figures == self.shape_figures { self.shape_items.saturating_sub(self.largest_shape_items) } else { 0 };
        self.transient_bytes().saturating_add(self.items.saturating_sub(let_go).saturating_mul(ITEM_BYTES)).saturating_add(self.media_bytes)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/index/read_cost/tests.rs"]
mod tests;
