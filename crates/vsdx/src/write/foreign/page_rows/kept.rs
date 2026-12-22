//! Relationship ids in the markup a shape keeps whole: a `ForeignData` on a shape whose `Type` is not `Foreign` is not read
//! but kept (`Shape::passthrough`), and its `Rel` still names a row of the part the shape is in.
//!
//! A part a save makes for a page that had none (`page_rows.rs`: a copy of a page) must have that row, or the copy shows nothing, so every
//! relationship id in a shape's kept markup gets its row ([`ids_of`]). A relationship id is an attribute whose local name is `id` and whose prefix is
//! bound to the relationships namespace where it is written ([`is_rel_id`]): by the nearest declaration of the prefix on the way down from the root of
//! the part, as the page keeps it, and for `r` with none by the root the writer makes, which binds `r` to it (`model::root_attrs`). The spelling is
//! the file's. The declarations in force are a chain of [`Frame`]s that share what the model holds, so the walk's stack holds one pointer for each
//! element waiting; every element, attribute and declaration looked at and every entry copied is counted (`work::kept_steps`, `work::kept_entries_copied`).

mod found;
mod frame;

use found::Found;
pub(super) use frame::Frame;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use diacraft_container::limits::XML_DEPTH_CEILING;
use diacraft_doc::{Passthrough, Placed, RawAttrs, RawElement, RawNode};

use crate::ns::NS_REL;

/// The most relationship ids one kept node names that get rows: a `ForeignData` names one, and a node that names more than this many is a hostile one (a labelled choice), whose other ids are
/// written as they are.
pub(super) const MAX_IDS_PER_NODE: usize = 16;

/// What a prefix is bound to.
enum Bound<'a> {
    To(&'a str),
    /// No declaration of it is among the [`MAX_LOOKUP`](crate::write::foreign::page_rows::kept::frame::MAX_LOOKUP) innermost.
    Undeclared,
}

/// A relationship id of a shape's kept markup: the place of the node it is in among the shape's kept nodes, and the id, as the model holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct KeptId {
    pub at: usize,
    pub id: Arc<str>,
}

/// The new ids of the relationship ids of some kept nodes: by the place of the node, the old id and the new one.
pub(super) type Renames = HashMap<usize, HashMap<Arc<str>, Arc<str>>>;

/// The attributes of an element as the model holds them, each name and value shared.
fn pairs(attrs: &RawAttrs) -> impl Iterator<Item = &(Arc<str>, Arc<str>)> {
    attrs.shared_list().into_iter().flat_map(|list| list.iter())
}

/// Whether an attribute's name may be a relationship id: a prefix that is not `xmlns`, and the local name `id`.
fn may_be_id(name: &str) -> bool {
    matches!(name.split_once(':'), Some((prefix, "id")) if prefix != "xmlns")
}

/// Whether the attribute `name` is a relationship id where `frame` is in force: its prefix is bound to the relationships namespace, or it is `r` and declared nowhere, which the root a part is
/// written with binds.
fn is_rel_id(frame: &Frame, name: &str) -> bool {
    let Some((prefix, "id")) = name.split_once(':') else { return false };
    if prefix == "xmlns" {
        return false;
    }
    match frame.bound(prefix) {
        Bound::To(uri) => uri == NS_REL,
        Bound::Undeclared => prefix == "r",
    }
}

/// The local part of an element's name.
fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// The relationship ids of the kept nodes of a shape, `outer` in force around them: each id once for each node (the first place it has), at most [`MAX_IDS_PER_NODE`] of a node, in the order of
/// the nodes. **A kept `ForeignData`'s own `Rel` comes first**, the first child `Rel` that names one, as the reader takes it of one it reads: no markup beside it, however much, puts it
/// past the caps of its node.
pub(super) fn ids_of(kept: &Passthrough, outer: &Rc<Frame>) -> Vec<KeptId> {
    let mut out: Vec<KeptId> = Vec::new();
    for (at, placed) in kept.iter().enumerate() {
        let RawNode::Element(top) = &placed.node else { continue };
        let mut found = Found { at, seen: HashSet::new(), tries: 0 };
        crate::work::kept_step(1 + top.attrs.len());
        let top_frame = Frame::enter(outer, &top.attrs);
        if local(&top.name) == "ForeignData" {
            for child in &top.children {
                crate::work::kept_step(1);
                let RawNode::Element(rel) = child else { continue };
                if local(&rel.name) != "Rel" {
                    continue;
                }
                let before = out.len();
                let frame = Frame::enter(&top_frame, &rel.attrs);
                found.look(&rel.attrs, &frame, &mut out);
                if out.len() > before {
                    break;
                }
            }
        }
        if found.look(&top.attrs, &top_frame, &mut out) {
            continue;
        }
        // Each element waits with the frame of its parent, and its own is made when it is taken: the stack holds pointers, never lists of declarations.
        let mut stack: Vec<(&RawElement, Rc<Frame>)> =
            top.children.iter().rev().filter_map(|c| if let RawNode::Element(c) = c { Some((c, Rc::clone(&top_frame))) } else { None }).collect();
        while let Some((el, parent)) = stack.pop() {
            crate::work::kept_step(1 + el.attrs.len());
            let frame = Frame::enter(&parent, &el.attrs);
            if found.look(&el.attrs, &frame, &mut out) {
                break;
            }
            // The children last first, so that they are taken in order.
            for child in el.children.iter().rev() {
                if let RawNode::Element(c) = child {
                    stack.push((c, Rc::clone(&frame)));
                }
            }
        }
    }
    out
}

/// The ids a kept element may name a relationship by: an attribute `p:id` with any prefix but `xmlns`, at most [`MAX_IDS_PER_NODE`], as the model holds them. **More than the ids `ids_of`
/// finds** (no binding is looked at): what a page a copy came from holds is matched by the ids the copy names, which are the ones that count.
pub(super) fn prefixed_ids(el: &RawElement) -> Vec<Arc<str>> {
    let mut out: Vec<Arc<str>> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut stack: Vec<&RawElement> = vec![el];
    while let Some(e) = stack.pop() {
        crate::work::kept_step(1 + e.attrs.len());
        for (name, value) in pairs(&e.attrs) {
            if may_be_id(name) && seen.insert(value) {
                out.push(Arc::clone(value));
                if out.len() >= MAX_IDS_PER_NODE {
                    return out;
                }
            }
        }
        stack.extend(e.children.iter().filter_map(|c| match c {
            RawNode::Element(c) => Some(c),
            _ => None,
        }));
    }
    out
}

/// The kept nodes with the relationship ids of each node `renames` names changed as it says, `outer` in force around them: every attribute of an old id in that node, to the depth a part
/// is read to. The nodes it names are copied; the others are shared.
pub(super) fn renamed(kept: &Passthrough, renames: &Renames, outer: &Rc<Frame>) -> Passthrough {
    let nodes: Vec<Placed> = kept
        .iter()
        .enumerate()
        .map(|(at, placed)| match (&placed.node, renames.get(&at)) {
            (RawNode::Element(el), Some(mine)) => Placed { after: placed.after, node: RawNode::Element(rename_in(el, mine, outer, 0)) },
            _ => placed.clone(),
        })
        .collect();
    Passthrough::from_nodes(nodes)
}

fn rename_in(el: &RawElement, renames: &HashMap<Arc<str>, Arc<str>>, parent: &Rc<Frame>, depth: usize) -> RawElement {
    let frame = Frame::enter(parent, &el.attrs);
    crate::work::kept_copy(el.attrs.len());
    let attrs = RawAttrs::from_pairs(pairs(&el.attrs).map(|(name, value)| match renames.get(value) {
        Some(new) if is_rel_id(&frame, name) => (&**name, &**new),
        _ => (&**name, &**value),
    }));
    let children = if depth >= XML_DEPTH_CEILING {
        el.children.clone()
    } else {
        el.children
            .iter()
            .map(|c| match c {
                RawNode::Element(c) => RawNode::Element(rename_in(c, renames, &frame, depth.saturating_add(1))),
                other => other.clone(),
            })
            .collect()
    };
    RawElement { name: Arc::clone(&el.name), attrs, children }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/vsdx/src/write/foreign/page_rows/kept/tests.rs"]
mod tests;
