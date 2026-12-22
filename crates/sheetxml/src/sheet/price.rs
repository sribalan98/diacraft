//! What the objects of a read cost the model, in bytes: the prices a [`crate::SheetReader`] charges its byte budget for what it builds, and the
//! prices a format that reads shapes, text and pictures on top of it charges for its own objects.
//!
//! **A price is the bytes the allocator hands out for an object, and never less**, so that a read that passes its budget cannot abort at an
//! allocation. The sizes of the model's types are read from the types ([`std::mem::size_of`]), so a field the model gains raises the price with
//! it; what a type cannot say is measured, and `integration-tests/crates/vsdx/it/read/cost/memory_price.rs` holds each measure against the growth
//! of a process. A string or a buffer is priced at the law the memory tests hold an allocation to ([`block`]), and a charge adds an eighth
//! ([`with_margin`]), so a kind made mostly of long text is charged more than nine eighths of its length. A map of cells is priced at the worst
//! a file's order can make it ([`cells_map_bytes`]), and a node and a cell of a small place at no less than the engine's count gives them
//! ([`CELLS_LEAF_PRICE`], [`cell_floor`]): the ledger holds a drawing to its charge while it is open, and the engine's edits grow that count.

use std::mem::size_of;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{CellExtra, CellName, Placed, Row, Section, Sheet};

use crate::model::cost::{MODEL_CELLS_INNER_BYTES, MODEL_CELLS_LEAF_BYTES, chunk, element_bytes, push_bytes, vec_bytes};
use crate::model::vocab::el;

/// The bytes the model holds for each node of a parsed formula: the formula crate's own figure (72 bytes for the arguments of a call, a node of a sum of
/// numbers 25), taken at the dearest and rounded to what a tree of names costs. The reader of a drawing charges the same (`diacraft-odg`).
pub const FORMULA_NODE_BYTES: u64 = 128;

/// The margin a charge for something the model holds is given, in eighths of the price, over the price itself (**one eighth**): the prices are the bytes the
/// allocator hands out for each object and the ones measured are at most 2 percent under the growth of a process in the dearest kinds of file, and the allocator
/// holds what it has freed beside what it hands out again (a tree that is dropped leaves holes the next part's model fills in the order it likes). The margin is
/// not on what is counted from the thing itself, a tree or a picture ([`crate::SheetReader::take_exact`]).
pub const MODEL_MARGIN_EIGHTHS: u64 = 1;

/// An `Arc<Formula>`: the two counts and the formula (its source, an `Arc<str>` held beside, and its tree, whose nodes are [`FORMULA_NODE_BYTES`] each).
pub const FORMULA_BYTES: u64 = chunk(16 + size_of::<diacraft_formula::Formula>()) as u64;

/// An `Arc<Row>`: the counts and the row. Its place in the list of its section is [`push_bytes`] of [`POINTER_BYTES`].
pub const ROW_BYTES: u64 = chunk(16 + size_of::<Row>()) as u64;

/// An `Arc<Section>`: the counts and the section. Its place in its sheet's list is [`push_bytes`] of [`POINTER_BYTES`].
pub const SECTION_BYTES: u64 = chunk(16 + size_of::<Section>()) as u64;

/// An `Arc<Sheet>`: the counts and the sheet.
pub const SHEET_BYTES: u64 = chunk(16 + size_of::<Sheet>()) as u64;

/// An `Arc<CellExtra>`: the counts and what a cell holds that few have.
pub const CELL_EXTRA_BYTES: u64 = chunk(16 + size_of::<CellExtra>()) as u64;

/// A reference to a row, a section or a shape in the list that holds it.
pub const POINTER_BYTES: usize = size_of::<Arc<Row>>();

/// A kept node with its place, as the list of one element's kept nodes holds it.
pub const PLACED_BYTES: usize = size_of::<Placed>();

/// A node of kept markup, as the list of children of a kept element holds it.
pub const RAW_NODE_BYTES: usize = size_of::<diacraft_doc::RawNode>();

/// An attribute of kept markup, a pair of names, as the list of one element's attributes holds it.
pub const PAIR_BYTES: usize = size_of::<(Arc<str>, Arc<str>)>();

/// The entry a string that repeats in every file (a unit, an error word, a row type) has in the table of such strings: its key, the table's slot at its
/// least full, and the pointer it holds. At most 4,096 are made.
pub const INTERN_ENTRY_BYTES: u64 = 160;

/// What a name noted in a set costs while a sheet or a section is read: the bucket at its least full, the `String`, and the text beside it ([`heap`]).
pub const SEEN_ENTRY_BYTES: u64 = 64;

/// The entry an order has in the table of the orders a reader has met: the bucket at its least full, and the pointer it holds. At most 4,096 are made, and each is charged with its
/// list.
pub const ORDER_ENTRY_BYTES: u64 = 64;

/// A leaf of the map of cells as it is priced: **the law's figure for it** ([`MODEL_CELLS_LEAF_BYTES`], 1,344 bytes), so that its charge with the margin is that, and not glibc's chunk of
/// it with the margin (1,314), which is under the figure the engine's count gives a leaf.
pub const CELLS_LEAF_PRICE: u64 = priced_for(MODEL_CELLS_LEAF_BYTES);

/// An inner node of that map as it is priced: the law's figure ([`MODEL_CELLS_INNER_BYTES`], 1,440 bytes), as [`CELLS_LEAF_PRICE`] is.
pub const CELLS_INNER_PRICE: u64 = priced_for(MODEL_CELLS_INNER_BYTES);

/// The cells the first leaf of a map holds.
pub(crate) const CELLS_LEAF_SLOTS: usize = 11;

/// What an allocation of `n` bytes is priced at: **the bytes asked for and 24 more, rounded up to sixteen and never under thirty-two**. The 24 are
/// the most glibc adds to an allocation of eight bytes or more (it hands out [`chunk`], `n` and 8 rounded up to 16), and the allowance the memory tests give each
/// allocation a read keeps (`integration-tests/crates/vsdx/it/read/cost/memory_counted.rs`, the law): a price of `chunk` is under it by 16 for most `n`, which an
/// eighth of margin covers only on an allocation of 128 bytes or more.
#[must_use]
pub const fn block(n: usize) -> u64 {
    let b = n.saturating_add(24).div_ceil(16).saturating_mul(16);
    (if b < 32 { 32 } else { b }) as u64
}

/// The bytes of an `Arc<str>` of `len` bytes: the two counts and the text, as one allocation ([`block`]).
#[must_use]
pub const fn arc_str(len: usize) -> u64 {
    block(16usize.saturating_add(len))
}

/// The bytes of the allocation behind a `String` or a `Vec<u8>` of `len` bytes ([`block`]).
#[must_use]
pub const fn heap(len: usize) -> u64 {
    block(len)
}

/// What a price `n` is charged: the price and an eighth of it ([`MODEL_MARGIN_EIGHTHS`]). What [`crate::SheetReader::take_bytes`] takes, so that a caller that took it
/// and does not keep what it paid for gives back exactly this ([`crate::SheetReader::give_bytes`]).
#[must_use]
pub const fn with_margin(n: u64) -> u64 {
    n.saturating_add(n.div_ceil(8).saturating_mul(MODEL_MARGIN_EIGHTHS))
}

/// The price whose charge, with the margin ([`with_margin`]), is at least `count`: what a reader prices a thing at when its charge must not be under what the engine's count
/// ([`crate::model::held_bytes_of`]) gives it. `count` over nine eighths, rounded up, for a margin of an eighth: the count less its whole
/// ninths, which multiplies nothing, so that no count is too large for it (eight times a count past `u64::MAX / 8` is no number).
#[must_use]
pub const fn priced_for(count: u64) -> u64 {
    count - count / (8 + MODEL_MARGIN_EIGHTHS)
}

/// What a node of a parsed formula is charged, with the margin: the most nodes a byte budget can pay for is its bytes over this.
#[must_use]
pub(crate) const fn formula_node_bytes() -> u64 {
    FORMULA_NODE_BYTES + FORMULA_NODE_BYTES.div_ceil(8) * MODEL_MARGIN_EIGHTHS
}

/// What a list of `n` names, the order one place's cells were read in, costs when the reader makes it (a place that shares one costs nothing): the list behind its two counts, and its
/// names' slots. A name the catalogue does not list is a pointer to the same string the map holds.
#[must_use]
pub fn order_list_bytes(n: usize) -> u64 {
    block(16usize.saturating_add(size_of::<Vec<CellName>>())).saturating_add(block(n.saturating_mul(size_of::<CellName>())))
}

/// What a cell is priced at least, besides the node that holds it, when its place holds fewer than `CELLS_LEAF_SLOTS` before it: **what the engine's count gives it**, the figure of
/// its element and the characters it holds (`chars`: its name, and the text of its value, unit, error and formula), as a price whose charge is that. A cell in a place of more is no
/// nearer the count for it: the nodes of such a place are priced at five a leaf, where the count has eleven, and cover the difference of every cell after the first leaf.
#[must_use]
pub fn cell_floor(chars: usize) -> u64 {
    priced_for(element_bytes(el::CELL).saturating_add(u64::try_from(chars).unwrap_or(u64::MAX)))
}

/// The bytes of the nodes of a map of `n` cells, **at the worst a file can make them**: the first leaf holds eleven, and past eleven every node but the root
/// holds at least five entries (and an inner node at least six children), whatever order the cells were put in. A leaf is [`CELLS_LEAF_PRICE`] and an inner
/// node [`CELLS_INNER_PRICE`].
#[must_use]
pub fn cells_map_bytes(n: usize) -> u64 {
    if n == 0 {
        return 0;
    }
    if n <= 11 {
        return CELLS_LEAF_PRICE;
    }
    let leaves = n.div_ceil(5);
    let mut total = (leaves as u64).saturating_mul(CELLS_LEAF_PRICE);
    let mut level = leaves;
    while level > 1 {
        level = level.div_ceil(6);
        total = total.saturating_add((level as u64).saturating_mul(CELLS_INNER_PRICE));
    }
    total
}

/// What putting one more cell in a place that holds `have` costs in nodes: the first leaf at the first cell, a split (a leaf and an inner node) at the twelfth,
/// and a leaf and its share of the inner nodes for each five after it, at the worst.
#[must_use]
pub fn cell_node_bytes(have: usize) -> u64 {
    cells_map_bytes(have.saturating_add(1)).saturating_sub(cells_map_bytes(have))
}

/// The bytes one more unknown attribute costs a list of `have` (the model's `RawAttrs`): the growth of the list, and the two names.
#[must_use]
pub fn raw_attr_bytes(have: usize, name: usize, value: usize) -> u64 {
    push_bytes(have, PAIR_BYTES).saturating_add(arc_str(name)).saturating_add(arc_str(value))
}

/// What the list of the children of a kept element costs: the list made whole holds what it has ([`heap`]), and **the engine's count gives it the room a list made by pushes has**, four at the
/// first ([`vec_bytes`]), which a charge is not under (at the price of the list alone, each element that holds one child would be 128 bytes under the count).
#[must_use]
pub fn children_bytes(n: usize) -> u64 {
    heap(n.saturating_mul(RAW_NODE_BYTES)).max(priced_for(vec_bytes(n, RAW_NODE_BYTES)))
}

/// What a text, a comment or an instruction costs inside a kept element, beyond the slot it has in the list of its parent's children.
fn node_bytes(node: &Node) -> u64 {
    match node {
        Node::Text(t) | Node::CData(t) | Node::Comment(t) => arc_str(t.len()),
        Node::Pi { target, data } => arc_str(target.len()).saturating_add(arc_str(data.len())),
        Node::El(_) => 0,
    }
}

/// What the model holds when it keeps an element whole (`raw_element`): its name and attributes, its list of children, and everything in it, all the way down,
/// **beyond the slot the element has in the list that holds it** (a [`PLACED_BYTES`] entry of a passthrough, charged by [`push_bytes`] of the list's length, or
/// a [`RAW_NODE_BYTES`] entry of its parent's children, which the parent's list counts). The lists are made whole from sized sources and hold what they have.
/// The walk keeps its own stack and does not recurse.
#[must_use]
pub fn kept_bytes(el: &El) -> u64 {
    let mut total = 0u64;
    let mut stack: Vec<&El> = vec![el];
    while let Some(e) = stack.pop() {
        total = total.saturating_add(arc_str(e.name.len()));
        if !e.attrs.is_empty() {
            // The `Arc` and the list it holds, and each pair and its two names.
            total = total.saturating_add(block(16 + 24)).saturating_add(heap(e.attrs.len().saturating_mul(PAIR_BYTES)));
            for (k, v) in &e.attrs {
                total = total.saturating_add(arc_str(k.len())).saturating_add(arc_str(v.len()));
            }
        }
        if !e.children.is_empty() {
            total = total.saturating_add(children_bytes(e.children.len()));
            for node in &e.children {
                match node {
                    Node::El(child) => stack.push(child),
                    other => total = total.saturating_add(node_bytes(other)),
                }
            }
        }
    }
    total
}

/// What keeping one text, comment or instruction node costs in a passthrough that holds `have`: its place in the list, and what it holds.
#[must_use]
pub(crate) fn kept_other_bytes(have: usize, node: &Node) -> u64 {
    push_bytes(have, PLACED_BYTES).saturating_add(node_bytes(node))
}

/// What keeping an element whole costs in a passthrough that holds `have`: its place in the list, and [`kept_bytes`].
#[must_use]
pub(crate) fn kept_element_bytes(have: usize, el: &El) -> u64 {
    push_bytes(have, PLACED_BYTES).saturating_add(kept_bytes(el))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/sheet/price/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/sheetxml/src/sheet/price/kani_k8.rs"]
mod kani_k8;
