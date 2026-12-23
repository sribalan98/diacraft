//! What the model costs, in bytes: the price the decoder charges a [`super::Budget`] for what it builds, so that a file that passes the budget
//! cannot make the process abort at an allocation.
//!
//! An element costs one item and the bytes of what it builds besides its attributes and text ([`element_bytes`]): an empty `<shape/>` is 8 bytes
//! of file and is charged 448 of model. The figures are counted, not read off the resident size, which misses a vector's untouched room and moves
//! with the platform's allocator: `integration-tests/crates/sheetxml/it/model/vocab/model_memory.rs` counts what the model keeps with the test
//! binary's allocator, each kind alone in its place and in a process of its own, and holds each figure to the law of [`law_bytes`], which covers
//! the allocator the app ships with. Text is charged at nine eighths ([`text_bytes`]), a formula's tree for the strings it copies
//! (`tree_text_bytes`), and a place for the nodes or room it makes ([`cells_bytes`], [`vec_bytes`], [`push_bytes`]): one cell makes a leaf of
//! eleven, one kept node room for four. The figures are not part of the format, and a decode one build passes another may refuse.

use super::vocab::el;

/// What [`element_bytes`] gives a page, named for the reader that charges at least what the engine's count gives (`diacraft-vsdx`'s `cost::PAGE_BYTES`): a test holds the two together.
pub const PAGE_ELEMENT_BYTES: u64 = 704;

/// What [`element_bytes`] gives a sheet (and a few other elements of the figure), named as [`PAGE_ELEMENT_BYTES`] is.
pub const SHEET_ELEMENT_BYTES: u64 = 32;

/// What an attribute costs the model beyond the bytes of its text: a string of its own (a header, and the allocator's rounding) or a field.
pub const ATTR_BYTES: u64 = 32;

/// What an unknown element costs once kept, in the native slot of its owner (a `RawElement` and its place in a list, and the frame the copy used): measured
/// at 385 bytes with the same margin as [`element_bytes`].
pub const UNKNOWN_ELEMENT_BYTES: u64 = 496;
/// What an unknown attribute costs once kept (a pair of strings in a list, and the pending pair it was read as): measured at 160 bytes, of which
/// [`ATTR_BYTES`] is charged for every attribute of an element, so that an unknown one costs 208 in all.
pub const UNKNOWN_ATTR_BYTES: u64 = 176;
/// What a text, a comment or an instruction inside a kept unknown element costs once kept: measured at 70, 77 and 114 bytes.
pub const UNKNOWN_TEXT_BYTES: u64 = 96;
pub const UNKNOWN_COMMENT_BYTES: u64 = 96;
pub const UNKNOWN_PI_BYTES: u64 = 144;
/// What a bare text node among the parts of a text costs (a part, and the string).
pub const TEXT_PART_BYTES: u64 = 96;

/// The bytes a node of the map of cells is asked for: eleven keys and eleven values, and a parent pointer and two counts (the standard library's layout).
const CELLS_LEAF_REQUEST: usize =
    ((11 * (std::mem::size_of::<diacraft_doc::CellName>() + std::mem::size_of::<diacraft_doc::Cell>()) + 12).div_ceil(8)) * 8;

/// A leaf of the map of cells **as the decoder charges it**: the node at the law ([`law_bytes`]), where `CELLS_LEAF_BYTES` is glibc's chunk of it. A place that
/// holds one cell keeps the leaf of eleven (1,160 bytes asked for), which the law holds to 1,329 and glibc's chunk prices at 1,168: at the chunk's price, rows,
/// sections and shapes of one or two cells fall short of the law.
pub const MODEL_CELLS_LEAF_BYTES: u64 = law_bytes(CELLS_LEAF_REQUEST) as u64;
/// An inner node of that map as the decoder charges it: a leaf and twelve edges, at the law.
pub const MODEL_CELLS_INNER_BYTES: u64 = law_bytes(CELLS_LEAF_REQUEST + 12 * 8) as u64;

// ---------------------------------------------------------------------------------------------------------------------------------------- lists

/// A node of kept markup, as a list holds it.
pub const RAW_NODE_BYTES: usize = std::mem::size_of::<diacraft_doc::RawNode>();
/// A kept node with its place, as the list of one element's kept nodes holds it.
pub const PLACED_BYTES: usize = std::mem::size_of::<diacraft_doc::Placed>();
/// An attribute of kept markup, a pair of names, as the list of one element's attributes holds it.
pub const ATTR_PAIR_BYTES: usize = std::mem::size_of::<(std::sync::Arc<str>, std::sync::Arc<str>)>();
/// The reference count around the list of kept nodes or attributes of one element, and the list's own header (a pointer, a capacity and a length).
pub const LIST_HEADER_BYTES: u64 = chunk(16 + 24) as u64;

// ---------------------------------------------------------------------------------------------------------------------------------------- trees

/// What the XML reader's tree of a part costs for each item (an element, an attribute, a text), **at the worst, at the peak while the part is parsed**: 151 bytes
/// of resident memory measured (`model_pools.rs`: eighteen shapes of tree, the worst an element with a million attributes, and the peak read while the tree is made,
/// where a list that grows holds more than it needs and one that moves holds the old beside the new). The container's parser grows its lists by an eighth and makes
/// an element's attributes to their count, and gives back what a finished element holds beyond its entries (with lists that double, the peak is 330 for an element
/// with one child). **A string longer than a small allocation adds its bytes**, which the budget counts in the part's bytes ([`super::OPEN_PART_BYTES`], twice).
pub const TREE_ITEM_BYTES: u64 = 160;

/// What a process holds before it opens a drawing, as an address space: the executable and its libraries, the stacks of its threads and the arenas the
/// allocator reserves. Measured at about 180 MiB in the test process; the figure is a quarter above and rounded.
pub const BASE_BYTES: u64 = 256 << 20;

/// What the model keeps of an element of each kind, in bytes, beyond its attributes and its text (which the decoder charges besides): the
/// object the element builds, the allocations it holds, and its share of the vector or map it is put in, with the allocator's rounding and the slack of a
/// vector that grew by doubling. **Measured** (`integration-tests/crates/sheetxml/it/model/vocab/model_memory.rs`: each kind decoded in a process of its own, as what the model keeps,
/// counted by the allocator, and as the growth of the process at its peak before) and set a quarter above the largest of the two cases measured
/// for it, an element with only the attributes it must have and one with all of them, rounded up to 16. The same test holds every kind to it, so a field the model
/// gains makes it fail, and not a file abort the process.
pub fn element_bytes(local: &str) -> u64 {
    match local {
        el::PAGE => PAGE_ELEMENT_BYTES,
        el::MASTER => 288,
        el::SHAPE => 448,
        el::THEME => 896,
        el::TEXT => 256,
        el::CELL => 80,
        el::SECTION => 288,
        el::ROW => 224,
        el::STYLE => 368,
        el::PARAGRAPH => 368,
        el::KEPT_STYLE => 208,
        el::EXT => 208,
        el::PAGE_REF => 192,
        el::KEPT => 192,
        el::COLOR => 176,
        el::CHARS | el::FLD => 208,
        el::ODF_RAW => 176,
        el::TEXT_STYLE | el::MASTER_REF | el::EXTRA | el::ATTR | el::PROPS | el::VSDX_HELD => 128,
        el::KEPT_COMMENT | el::KEPT_PI => 144,
        el::LEVEL | el::ELEMENT | el::LIST | el::ITEM => 96,
        el::HELD | el::LINK => 112,
        el::DEFINITION => 160,
        el::FOREIGN => 112,
        el::PICTURE | el::ODF_ROOT | el::MANIFEST_ROW | el::HELD_STYLE | el::KEPT_TEXT | el::BLOB => 96,
        el::KEPT_EL => 80,
        // Counted: what the model keeps of each at the count that leaves its vector's room at its emptiest, a quarter above glibc's own count of
        // its bytes in use, and never under the count with the most the allocator may add to each allocation. A connect is 72 bytes in the vector of a page's
        // connects, and keeps room for two at the worst; a run alone in its paragraph keeps room for four. The relationship, the custom property, the content-type
        // row, the part, the font and the entry of the VSDX records are a quarter above that count with an eighth more, which the law holds for the
        // size classes of the app's allocator.
        el::CONNECT => 192,
        el::REL => 352,
        el::RUN => 256,
        el::CUSTOM => 272,
        // A comment: the struct, its place in a chunk of the list and the Arc it is behind; its texts are charged as text.
        el::COMMENT_ENTRY => 352,
        el::COMMENT_AUTHOR => 256,
        el::COMMENT_LIST => 128,
        // A validation, a rule set, a rule and an issue: the struct, its place in a list and the `Arc` it is behind; their texts are charged as text.
        el::VALIDATION => 192,
        el::RULE_SET => 384,
        el::RULE => 320,
        el::ISSUE => 160,
        // The data sets: the struct of each, its place in its list and the `Arc`s it is behind; their texts, and the room of a row's values, are charged besides.
        el::DATA_RECORDSETS | el::DATA_CONNECTIONS | el::DATA_COLUMNS => 192,
        el::DATA_SET => 1024,
        el::DATA_SOURCE => 320,
        el::DATA_CONNECTION | el::DATA_RULE | el::DATA_MARKUP => 192,
        el::DATA_COLUMN => 384,
        el::DATA_ROW => 192,
        el::DATA_LINK | el::DATA_CONFLICT => 160,
        el::DATA_KEPT | el::DATA_LEFT_OUT | el::DATA_SORT => 128,
        el::CONTENT_TYPE => 192,
        el::PART => 192,
        el::CP | el::PP | el::TP => 128,
        el::FONT | el::REST => 112,
        el::SHEET | el::ODF | el::LONG => SHEET_ELEMENT_BYTES,
        _ => 64,
    }
}

/// What text of `len` bytes is charged: **nine eighths of its length, rounded up**. The law of the memory tests holds what the model keeps
/// to its bytes and an eighth more for the size classes of the app's allocator (mimalloc rounds a block up to one of four sizes in each doubling), so text charged by
/// its length alone falls short of it by that eighth, which a kind made mostly of long text cannot make up elsewhere: a cell of a 10 KiB formula, a run of 64 KiB or a
/// kept string of 1 MiB would each be charged about nine tenths of what the law asks. Every name, value, formula, run and kept string the decoder charges by its length
/// is charged this (`Budget::charge_text`); the figures of the elements cover what they build around it.
#[must_use]
pub const fn text_bytes(len: usize) -> u64 {
    // A `usize` is at most 64 bits on every target the workspace builds.
    let len = len as u64;
    len.saturating_add(len.div_ceil(8))
}

/// The bytes of the strings **a formula's tree** holds: its string literals, its GUIDs and currency codes, and the names of its references, calls,
/// qualifiers and indexes. Each is an allocation of its own that copies a part of the formula's text, which the formula holds as its source besides, so that a
/// formula that is one string of 10 KiB keeps 20 KiB: the decoder charges them as text ([`text_bytes`]) beside the nodes of the tree. Never more than the text, and
/// nothing for a formula whose text did not parse (its error holds no string). The walk keeps its own stack and does not recurse.
#[must_use]
pub(crate) fn tree_text_bytes(formula: &diacraft_formula::Formula) -> usize {
    use diacraft_formula::{Expr, Index, Qualifier, Segment};
    fn segments(path: &[Segment]) -> usize {
        path.iter()
            .map(|s| {
                let index = match &s.index {
                    Some(Index::Name(name)) => name.len(),
                    _ => 0,
                };
                s.name.len().saturating_add(index)
            })
            .fold(0usize, usize::saturating_add)
    }
    let Ok(root) = &formula.ast else { return 0 };
    let mut total = 0usize;
    let mut stack: Vec<&Expr> = vec![root];
    while let Some(e) = stack.pop() {
        let mut qualifiers: &[Qualifier] = &[];
        match e {
            Expr::Str(s) | Expr::Guid(s) => total = total.saturating_add(s.len()),
            Expr::Currency { code, .. } => total = total.saturating_add(code.len()),
            Expr::Ref(r) => {
                total = total.saturating_add(segments(&r.path));
                qualifiers = &r.qualifiers;
            }
            Expr::Call(c) => {
                total = total.saturating_add(c.name.len());
                stack.extend(c.args.iter().flatten());
                qualifiers = &c.qualifiers;
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Color { .. } => {}
        }
        for q in qualifiers {
            match q {
                Qualifier::Path(path) => total = total.saturating_add(segments(path)),
                Qualifier::Call { name, args } => {
                    total = total.saturating_add(name.len());
                    stack.extend(args.iter().flatten());
                }
            }
        }
    }
    total.min(formula.source.len())
}

// ---------------------------------------------------------------------------------------------------------------------------------------- cells

/// What the allocator makes of a request of `n` bytes: the chunk, 8 bytes more rounded up to 16 (glibc's), never less than 32.
pub const fn chunk(n: usize) -> usize {
    let c = n.saturating_add(8).div_ceil(16).saturating_mul(16);
    if c < 32 { 32 } else { c }
}

/// What the law of the memory tests holds an allocation of `n` bytes to (`integration-tests/crates/sheetxml/it/model/vocab/model_memory.rs`): the bytes, an eighth of them for the
/// size classes of the allocator the app ships with (mimalloc), and the most glibc adds to one (24), rounded up to 16. It is what [`chunk`] is to glibc alone.
pub const fn law_bytes(n: usize) -> usize {
    n.saturating_add(n / 8).saturating_add(24).div_ceil(16).saturating_mul(16)
}

/// The bytes of the nodes of a map of `n` cells **built from sorted pairs** (as the decoder builds it: `BTreeMap::from_iter` fills each node, and a map built
/// by inserting one cell at a time in an order a file chooses has leaves that are half empty, which is twice this), each node at the law
/// ([`MODEL_CELLS_LEAF_BYTES`], [`MODEL_CELLS_INNER_BYTES`]). The first leaf holds eleven; each leaf after it is a separator and eleven more; an inner node holds
/// twelve children. The cells' own allocations (a name) are [`element_bytes`]'s.
pub fn cells_bytes(n: usize) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut level = n.saturating_add(12) / 12;
    let mut total = (level as u64).saturating_mul(MODEL_CELLS_LEAF_BYTES);
    while level > 1 {
        level = level.div_ceil(12);
        total = total.saturating_add((level as u64).saturating_mul(MODEL_CELLS_INNER_BYTES));
    }
    total
}

/// What the decoder charges for a list of `n` names that no place before shared ([`diacraft_doc::Cells::read_order`]): the list behind its two counts, and its names' slots, each
/// at the law. A place that shares one costs nothing.
#[must_use]
pub fn order_bytes(n: usize) -> u64 {
    let list = law_bytes(16usize.saturating_add(std::mem::size_of::<Vec<diacraft_doc::CellName>>()));
    let slots = law_bytes(n.saturating_mul(std::mem::size_of::<diacraft_doc::CellName>()));
    u64::try_from(list.saturating_add(slots)).unwrap_or(u64::MAX)
}

/// The bytes a vector of entries of `size` bytes holds after `n` pushes: **room for four at the first push**, and twice as much each time it is full after
/// that. A list of one is as large as a list of four, which no per-entry figure measured on lists of thousands shows.
pub fn vec_bytes(n: usize, size: usize) -> u64 {
    if n == 0 {
        return 0;
    }
    chunk(n.checked_next_power_of_two().unwrap_or(usize::MAX).max(4).saturating_mul(size)) as u64
}

/// What pushing one more entry of `size` bytes onto a list of `have` adds to what the list holds: the growth of the vector, and its header at the first.
pub fn push_bytes(have: usize, size: usize) -> u64 {
    vec_bytes(have.saturating_add(1), size).saturating_sub(vec_bytes(have, size)).saturating_add(if have == 0 { LIST_HEADER_BYTES } else { 0 })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/cost/tests.rs"]
mod tests;
