//! The scan of one Rust file into its top-level items, each with its comments and attributes.
//!
//! The scan reads the code with its comments and literals blanked (found by [`crate::release::brands::rust_lexer`]), so a brace or a semicolon
//! in one ends nothing. It refuses a file it cannot split surely: unbalanced delimiters, an unknown item, or an ordinary comment that
//! touches both of its neighbours.

mod head;
mod kind;
mod refusal;
mod source;

pub use kind::Kind;
pub use refusal::Refusal;
pub use source::MOST_BYTES;
use std::ops::Range;

use source::Source;

/// One top-level item.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    pub kind: Kind,
    /// The item's name; the path of a `use`; the type of an `impl`; the path of a macro call.
    pub name: String,
    /// The type an `impl` block is for, when it has one name (a slice, a tuple or a qualified path has none).
    pub self_type: Option<String>,
    /// Whether an `impl` block implements a trait.
    pub trait_impl: bool,
    /// Whether the visibility is a bare `pub`.
    pub public: bool,
    /// Whether the item is under `cfg(test)` or `cfg(kani)`.
    pub test: bool,
    /// Whether the item carries a `cfg` attribute.
    pub gated: bool,
    /// Whether the item carries `#[macro_use]`.
    pub macro_use: bool,
    /// The bytes of the item, from its first comment or attribute to its last comment.
    pub span: Range<usize>,
    /// The bytes of the code itself: attributes, keyword and body.
    pub code: Range<usize>,
    /// The line (from 1) of the item's keyword.
    pub line: usize,
}

/// A file split into its items.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    /// The text with comments and literals blanked, byte for byte.
    pub mask: Vec<u8>,
    pub items: Vec<Item>,
    /// Where the comments after the last item start; the length of the text when there are none.
    pub footer: usize,
}

/// The file `text` split into its top-level items. It refuses a file whose comments it cannot give to an item surely.
pub fn scan(text: &str) -> Result<Scan, Refusal> {
    split(text, true)
}

/// The items of `text` for a reader that moves nothing: as [`scan`], but a comment that could belong to either of two items goes to the first.
pub fn scan_lenient(text: &str) -> Result<Scan, Refusal> {
    split(text, false)
}

fn split(text: &str, strict: bool) -> Result<Scan, Refusal> {
    let src = Source::new(text)?;
    let mut items: Vec<Item> = Vec::new();
    let mut end = src.preamble_end()?;
    if end > 0 {
        items.push(Item { span: 0..end, code: 0..end, line: 1, ..Item::default() });
    }
    while let Some(at) = src.next_code(end) {
        let (mut item, past) = src.item(at)?;
        let item_before = items.last().is_some_and(|i| i.kind != Kind::Preamble);
        let (trail, lead) = src.split_gap(end, at, item_before, strict)?;
        if let Some(previous) = items.last_mut() {
            previous.span.end = trail;
        }
        item.span = lead..past;
        end = past;
        items.push(item);
    }
    let item_before = items.last().is_some_and(|i| i.kind != Kind::Preamble);
    let (trail, footer) = src.split_gap(end, text.len(), item_before, strict)?;
    if let Some(last) = items.last_mut() {
        last.span.end = trail;
    }
    Ok(Scan { mask: src.mask, items, footer })
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/items/tests.rs"]
mod tests;
