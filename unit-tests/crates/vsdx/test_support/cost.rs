//! The reader's cost figures and the parse bound, for the tests.

pub use crate::read::cost::*;

use diacraft_opc::xml::ParseSize;

/// The most the tree of a part can hold, whatever the part is, from what is known of it before it is parsed: `items` items at [`TREE_ITEM_BYTES`] each, and the
/// characters in its strings, which are at most the text the parse reads (`size.text_bytes`) and which a text that is made of many pieces holds at up to twice what
/// it ends with (a string grows by doubling). No reader code calls it. The reader bounds a parse by [`TREE_ITEM_BYTES`] an item beside [`parse_fixed_bytes`]
/// (`Reader::xml_limits`), and the test of `unheld.rs` holds each kind of tree to [`TREE_ITEM_BYTES`] an item beyond twice the text, which is this bound.
#[must_use]
pub fn tree_bound(items: u64, size: ParseSize) -> u64 {
    items.saturating_mul(TREE_ITEM_BYTES).saturating_add(size.text_bytes.saturating_mul(2))
}
