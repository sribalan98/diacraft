//! `state.xml`: the identifier ledger and the content stamp (the public spec's 2.7), the bookkeeping of the program that wrote the file
//! and not part of the drawing's content.
//!
//! The rules of the ledger and of the stamp are 2.7: a ledger can raise a mark and never lower one, the highest of two rows for a page
//! is taken, and a row for a page the drawing lacks is ignored. A reader ignores the elements and attributes it does not know, and a part
//! with none is an empty state: every mark is 0 and the stamp is unknown. **What a hostile ledger costs** is 6.4: the part is one tree of
//! at most 2 million items, so a ledger has 666,666 rows at the most, each walked once, and a mark is kept only for a page the drawing
//! has. `integration-tests/crates/native/it/ledger_cost.rs` counts it (an event of the parser for each row, and nothing that grows
//! faster); a ledger past the tree is refused as `xml_too_complex` at the item that passes it.

use std::collections::{BTreeMap, HashSet};

use diacraft_container::xml::{El, Node, to_bytes};
use diacraft_doc::{Document, Shape, digits};
use diacraft_sheetxml::model::{Stamp, URN};

use crate::error::NativeError;
use crate::xmlns::{Declarations, attr, is_ours};

const PREFIX: &str = "diacraft";

/// The identifier ledger: for each page `id`, the highest shape `id` ever given to a shape of that page (a `u32`; a page with no mark is not in it).
/// `4294967295` is a mark like any other: **the first `id` above it does not exist**, and it is the engine that says so.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger(pub BTreeMap<u32, u32>);

/// The bookkeeping `state.xml` holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The ledger (2.7).
    pub ledger: Ledger,
    /// The content stamp of the model when the drawing was read from a foreign file, if it was (3.17).
    pub content_stamp: Option<Stamp>,
}

/// A whole number in decimal digits, up to ten of them, that fits a `u32`.
fn number(text: &str) -> Option<u32> {
    if text.len() > 10 {
        return None;
    }
    digits(text)
}

/// The highest shape `id` on each page of `doc`, nested shapes included: a page with no shape is not in the map. A deleted-member marker is no shape,
/// so its `id`, the highest there is in a file, is no mark: a mark of it would leave no `id` for a new shape.
///
/// A walk with a stack of its own, so that a group nested to the model's 200 levels costs no recursion; it visits each shape once.
pub(crate) fn highest_ids(doc: &Document) -> BTreeMap<u32, u32> {
    let mut out: BTreeMap<u32, u32> = BTreeMap::new();
    for page in doc.pages.iter() {
        let mut highest: Option<u32> = None;
        let mut stack: Vec<&Shape> = page.shapes.iter().map(|s| &**s).collect();
        while let Some(shape) = stack.pop() {
            if !shape.del {
                highest = Some(highest.map_or(shape.id, |h| h.max(shape.id)));
            }
            stack.extend(shape.children.iter().map(|s| &**s));
        }
        if let Some(h) = highest {
            let slot = out.entry(page.id).or_insert(h);
            *slot = (*slot).max(h);
        }
    }
    out
}

/// Reads `state.xml` from its tree for a drawing whose pages have the `id`s in `pages`, and raises each mark to the highest shape `id` of its page (`highest`).
/// The elements and attributes it does not know are ignored; a `content-stamp` that is not a stamp, and a `ledger` row without a `page` or a `mark`, or with a
/// number that is not one, make the part damaged.
pub(crate) fn parse(root: &El, pages: &HashSet<u32>, highest: &BTreeMap<u32, u32>) -> Result<State, NativeError> {
    let bad = || NativeError::damaged("state_malformed");
    let own = Declarations::of(root).ok_or_else(bad)?;
    if root.local() != "state" || !is_ours(root, &own, None) {
        return Err(bad());
    }
    let content_stamp = match attr(root, "content-stamp") {
        None => None,
        Some(text) => Some(Stamp::parse(text).ok_or_else(bad)?),
    };
    let mut marks: BTreeMap<u32, u32> = BTreeMap::new();
    for child in root.children.iter().filter_map(|n| if let Node::El(e) = n { Some(e) } else { None }) {
        let theirs = Declarations::of(child).ok_or_else(bad)?;
        if child.local() != "ledger" || !is_ours(child, &theirs, Some(&own)) {
            continue;
        }
        let page = attr(child, "page").and_then(number).ok_or_else(bad)?;
        let mark = attr(child, "mark").and_then(number).ok_or_else(bad)?;
        // A row for a page the drawing does not have is ignored; the highest of the rows for a page is its mark.
        if pages.contains(&page) {
            let slot = marks.entry(page).or_insert(mark);
            *slot = (*slot).max(mark);
        }
    }
    // A ledger raises a mark and never lowers one: no mark is below the highest shape `id` of its page.
    for (page, shape) in highest {
        let slot = marks.entry(*page).or_insert(*shape);
        *slot = (*slot).max(*shape);
    }
    marks.retain(|_, mark| *mark > 0);
    Ok(State { ledger: Ledger(marks), content_stamp })
}

/// The bytes of `state.xml` for a drawing with pages `pages` whose shapes have the highest `id`s `highest`: the content stamp when there is one, and a `ledger` row
/// for each page that has a mark above 0, in page order, the mark being the state's raised to the highest shape `id` of its page (so the file never lowers one).
/// A row for a page the drawing lacks is not written, and a page appears once.
pub(crate) fn write(state: &State, pages: &[u32], highest: &BTreeMap<u32, u32>) -> Result<Vec<u8>, NativeError> {
    let mut root = El { name: format!("{PREFIX}:state"), attrs: vec![(format!("xmlns:{PREFIX}"), URN.to_owned())], children: Vec::new() };
    if let Some(stamp) = state.content_stamp {
        root.attrs.push(("content-stamp".to_owned(), stamp.text()));
    }
    let mut written: BTreeMap<u32, u32> = BTreeMap::new();
    for page in pages {
        let mark = state.ledger.0.get(page).copied().unwrap_or(0).max(highest.get(page).copied().unwrap_or(0));
        if mark > 0 {
            written.insert(*page, mark);
        }
    }
    for (page, mark) in written {
        let ledger = El {
            name: format!("{PREFIX}:ledger"),
            attrs: vec![("page".to_owned(), page.to_string()), ("mark".to_owned(), mark.to_string())],
            children: Vec::new(),
        };
        root.children.push(Node::El(ledger));
    }
    to_bytes(&root, &[], &[], true).map_err(|_| NativeError::Unwritable("the state part cannot be written"))
}
