//! What a read or a write of a package may hold: the container's limits, the file's own, and **the memory**.
//!
//! **The memory is counted per process.** [`Limits::max_memory`] is what this crate's read or write may take at once **beside what the
//! process holds already**: the engine gives [`Limits::beside`] the figure of everything else it holds (another open drawing, its file,
//! a stencil), as the VSDX reader's `Limits::max_memory` does, so that two sessions and a read share one budget. **A read** holds the
//! file, the archive's directory, the trees and bytes of the parts in hand, the blobs and the model ([`OPEN_WORST_BYTES`] adds them:
//! 2.9 GB at the largest file, of the 3 GB that `ulimit -v 3000000` leaves); its pools are set from `max_memory` before anything is made,
//! in the proportion the open's defaults have them, so it never holds more (`Limits::read_peak`, which a test holds to `max_memory`).
//! **A write** holds the model, the codec's room for the part in hand ([`SAVE_WORST_BYTES`] adds them) and the package this crate makes,
//! each taken from `max_memory` before it is made; the package is never more than [`Limits::max_file_bytes`].

mod pools;

use diacraft_container::zip::Entry;
use diacraft_sheetxml::model::cost::{BASE_BYTES, TREE_ITEM_BYTES};
use diacraft_sheetxml::model::{
    ADDRESS_SPACE_BYTES, Budget, OPEN_DOCUMENT_FREE_ITEMS, OPEN_ELEMENT_ITEMS, OPEN_FILE_BYTES, OPEN_PART_BYTES, OPEN_TREE_ITEMS, OPEN_WORST_BYTES,
    SAVE_WORST_BYTES, SECTION_STREAM_BYTES, open_limits, save_child_items, save_tree_items,
};

use crate::error::NativeError;

pub(crate) use pools::Pools;

/// What a read of a package holds in the worst case, apart from what a process has before it opens anything: the pools of [`OPEN_WORST_BYTES`] without
/// [`BASE_BYTES`]. The default of [`Limits::max_memory`].
pub const MAX_MEMORY: u64 = OPEN_WORST_BYTES - BASE_BYTES;

// A write holds the codec's own peak and the package it makes, which an open takes at the most as a file ([`OPEN_FILE_BYTES`]). The sum fits the address space with a
// twentieth to spare, as the two figures of the codec each do, which these constants say at compile time, **for a drawing whose children fit a tree of an open**
// ([`OPEN_TREE_ITEMS`]). (The serialized and the deflated copy of the part in hand are in the package's total while they are made, which is at most the package cap: a part of
// [`OPEN_PART_BYTES`] leaves that much less for the rest.) A child of more items, up to the child limit ([`OPEN_ELEMENT_ITEMS`]), is held beside the package by what
// [`Limits::for_save`] takes out of the memory the write may use for it, so the sum holds whatever the child.
const _: () = assert!(
    SAVE_WORST_BYTES - (OPEN_ELEMENT_ITEMS - OPEN_TREE_ITEMS) * TREE_ITEM_BYTES + OPEN_FILE_BYTES <= ADDRESS_SPACE_BYTES - ADDRESS_SPACE_BYTES / 20,
    "a save of the largest package does not fit the address space"
);

/// What a read or a write is held to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The container's: the entries, their sizes, the ratio, the names, and the XML of each part. The default is the codec's [`open_limits`]: 50,000 entries, a
    /// package of 512 MiB inflated and 256 MiB in an entry, a ratio of 1,000, and a tree of 2 million items at the depth of 512 that the format's parts are read at (the document
    /// part's, the manifest's and the state's are trees; **a page or a master part is read as a stream of its children**, each of which may be more than a tree, and the part as a
    /// whole is the format's 12 million items).
    pub container: diacraft_container::Limits,
    /// The most bytes a package file may be: [`OPEN_FILE_BYTES`], the package's cap and 64 MiB (the most the archive's directory and headers add to what its
    /// entries inflate to). A longer file is refused **before it is read**, and a package a write would make longer is refused before it is written.
    pub max_file_bytes: u64,
    /// The most bytes a read or a write of this crate may take at once beside what the process holds: [`MAX_MEMORY`] by default. See [`Limits::beside`].
    pub max_memory: u64,
    /// **The threads a read may use**, its own counted: 1, the default, makes no thread. More inflates the blobs the document names (its pictures and parts) on threads, each into a buffer
    /// the pool was charged for before the read began and of the size the directory states for it; **the document, the notes and every refusal are the single-threaded read's at any count**.
    /// A read holds the count to the address space that is left beside what it may hold (`diacraft_container::spare`).
    pub threads: usize,
}

impl Limits {
    /// The limits of a read or a write made beside `held` bytes that the process holds: the defaults, with the memory what is left of [`MAX_MEMORY`] (nothing, when
    /// `held` is all of it or more). **A read** is given these. A write is better given [`Limits::for_save`], which also takes out what the codec holds for a save.
    #[must_use]
    pub fn beside(held: u64) -> Limits {
        Limits { max_memory: MAX_MEMORY.saturating_sub(held), ..Limits::default() }
    }

    /// The limits of a save made when the process holds `held` bytes **in all, the model of the drawing included once**: what the caller passes is the figure it counts for
    /// the whole process (the engine's `held.total()`), and nothing else. A save holds, beside that, what the codec makes while it writes a part and no one else counts: **the
    /// tree of the child in hand** at the items that fit beside the model ([`save_child_items`]) and [`TREE_ITEM_BYTES`] an item, **the tables its check of equal sheets keeps**
    /// ([`SECTION_STREAM_BYTES`]) and **the bytes of a part** at the part cap ([`OPEN_PART_BYTES`]). This takes them out of what is left of [`MAX_MEMORY`], and what remains is
    /// [`Limits::max_memory`], the memory of the package itself, which this crate charges as it makes it; and the tree of a part is held to the items that fit
    /// (`container.xml.max_nodes`), so that the sum of the model and the tree is under the address space whatever the model.
    ///
    /// A process that holds so much that no tree of a part fits, or no memory is left for the package, is refused here in words, before anything is made.
    pub fn for_save(held: u64) -> Result<Limits, NativeError> {
        let items = save_tree_items(held);
        // The tree in hand is a child of a part, which may be more than a tree of an open: room is taken for the most it may have beside the model.
        let child = save_child_items(held);
        let transient = child.saturating_mul(TREE_ITEM_BYTES).saturating_add(SECTION_STREAM_BYTES).saturating_add(OPEN_PART_BYTES);
        let room = MAX_MEMORY.saturating_sub(held).saturating_sub(transient);
        if items == 0 || room == 0 {
            return Err(NativeError::TooLarge(
                "the drawing needs more memory to save than is free: the drawing and the other files that are open leave no room for the tree of a part and the package",
            ));
        }
        let mut limits = Limits { max_memory: room, ..Limits::default() };
        limits.container.xml.max_nodes = limits.container.xml.max_nodes.min(usize::try_from(items).unwrap_or(usize::MAX));
        Ok(limits)
    }
}

impl Default for Limits {
    fn default() -> Limits {
        Limits { container: open_limits(), max_file_bytes: OPEN_FILE_BYTES, max_memory: MAX_MEMORY, threads: 1 }
    }
}

/// The bytes an XML part may be, inflated, at `container`'s limits: the container's own cap of an entry, and never more than [`OPEN_PART_BYTES`] (a part is held
/// beside the tree made of it, and an entry that is a picture may be larger).
pub(crate) fn part_cap(container: &diacraft_container::Limits) -> u64 {
    container.max_part_bytes.min(OPEN_PART_BYTES)
}

/// What the directory of the archive in `bytes` takes in memory at the most: the rows the container counts for it (**the count the read is made by**, which is checked against the
/// directory it gives; at most twice the entries a package may have and sixteen; **without a count the most the file could hold**, a row being at least 46 bytes of the file), each kept as a range and a flag, and for each kept the container's
/// [`Entry`], two copies of its name and a few words. The names are in the file, so they come to no more than the file does.
pub(crate) fn directory_bytes(bytes: &[u8], container: &diacraft_container::Limits) -> u64 {
    let file_len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let most_rows = u64::try_from(container.max_parts.saturating_mul(2).saturating_add(16)).unwrap_or(u64::MAX);
    let by_size = (file_len / 46 + 1).min(most_rows);
    // The count is the container's own, the one the read makes the directory by (a rule of this crate's for where the end record stands would be another, since a comment can hold
    // a second one); a file it refuses has no count, and is charged as the most it could hold.
    let rows = diacraft_container::zip::directory_rows(bytes).map_or(by_size, |counted| counted.min(most_rows));
    let kept = rows.min(u64::try_from(container.max_parts).unwrap_or(u64::MAX));
    let name = u64::try_from(container.max_part_name_bytes).unwrap_or(u64::MAX);
    let names = file_len.min(kept.saturating_mul(name)).saturating_mul(2);
    let entry = u64::try_from(std::mem::size_of::<Entry>()).unwrap_or(u64::MAX).saturating_add(96);
    // The row of the directory kept as a range (16 bytes) and a flag each, for every row, and the entry for every one kept.
    rows.saturating_mul(32).saturating_add(kept.saturating_mul(entry)).saturating_add(names)
}

/// The bytes of the document part's tree that no pool counts: its first [`OPEN_DOCUMENT_FREE_ITEMS`] items, which the decode holds beside the tree of the child in hand and the
/// model (what it has beyond them is taken from the model's pool, [`Budget::reserve_tree`]). The tree is parsed at the items of the tree pool, so a pool of fewer holds a
/// tree of fewer. [`OPEN_WORST_BYTES`] holds this much beside the pools, and [`pools`] takes it out of the room before it shares the rest (shared out
/// with the rest, it would let a read short of memory hold this much more than `max_memory`).
pub(crate) fn document_tree_bytes(tree_items: u64) -> u64 {
    tree_items.min(OPEN_DOCUMENT_FREE_ITEMS).saturating_mul(TREE_ITEM_BYTES)
}

/// The pools of a read of the file `bytes` at `limits`, or the refusal in words that the file leaves no room: the file is held by the caller, the directory and the document
/// part's tree (up to what no pool counts) are taken, and what is left is shared by the tree of a part, the two copies of the part's bytes, the blobs and the model.
pub(crate) fn pools(limits: &Limits, bytes: &[u8]) -> Result<Pools, NativeError> {
    let file_len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let open = Budget::for_open(&limits.container);
    let tree_items = u64::try_from(limits.container.xml.max_nodes).unwrap_or(u64::MAX).min(OPEN_TREE_ITEMS);
    let part_bytes = part_cap(&limits.container);
    let wanted = tree_items
        .saturating_mul(TREE_ITEM_BYTES)
        .saturating_add(part_bytes.saturating_mul(2))
        .saturating_add(open.blob_bytes)
        .saturating_add(open.bytes);
    let taken = file_len.saturating_add(directory_bytes(bytes, &limits.container));
    let no_room = || {
        NativeError::TooLarge("the file needs more memory to open than is free: the drawing and the other files that are open leave no room for it")
    };
    let room = limits.max_memory.checked_sub(taken).filter(|room| *room > 0).ok_or_else(no_room)?;
    // What a pool of `part` gets when `room` is shared out in proportion to what the pools want (the pool itself, when the room holds them all).
    let share = |part: u64, room: u64| -> u64 {
        if wanted <= room || wanted == 0 { part } else { u64::try_from(u128::from(part) * u128::from(room) / u128::from(wanted)).unwrap_or(u64::MAX) }
    };
    // The document part's tree is held beside the pools, and is taken out of the room before the rest is shared. It is no larger than the tree pool would be if the room were shared
    // out whole, and the pool that is left after it is taken is no larger than that: what is held is never more than what was taken.
    let room = room.saturating_sub(document_tree_bytes(share(tree_items, room)));
    if room == 0 {
        return Err(no_room());
    }
    let scale = |part: u64| -> u64 { share(part, room) };
    Ok(Pools {
        items: open.items,
        tree_items: scale(tree_items),
        part_bytes: scale(part_bytes),
        blob_bytes: scale(open.blob_bytes),
        model_bytes: scale(open.bytes),
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/native/src/limits/tests.rs"]
mod tests;
