//! The gathering and writing of an automatic style's remainder: the properties elements that hold what no cell reads.

use diacraft_container::xml::El;
use diacraft_doc::{RawAttrs, RawElement, RawNode};

use super::super::Collect;
use crate::error::OdgError;
use crate::read::elements::shapes::{element_cost, raw_element_in};
use crate::read::values::names::{Attrs, Names, Ns};
use crate::read::{Reader, elements};

/// A properties element's name, the attributes it holds that no cell reads and its children that nothing reads.
pub(super) type Holder<'t> = (&'t str, Vec<(&'t str, &'t str)>, Vec<(&'t El, &'t El)>);

/// Whether the element of an automatic style of `kind` holds an attribute besides its names and its family. **The parent of a graphic style is a name too**: it is the link of the shape to a
/// style sheet, which the model holds; the parent of a paragraph or text style is in no cell, and what it gives is lost to a writer that does not know it.
pub(super) fn states_more(attrs: &Attrs<'_>, kind: &str) -> bool {
    let named = |local: &str| matches!(local, "name" | "display-name" | "family") || (local == "parent-style-name" && kind == "graphic");
    attrs.iter().any(|a| a.ns != Ns::Style || !named(a.local))
}

/// The properties elements that hold something, in the order they were met, and the items and bytes they cost.
pub(super) fn gather_holders<'t>(collect: &Collect<'t>, attrs: &Attrs<'t>, el: &'t El) -> (Vec<Holder<'t>>, usize, usize) {
    let mut holders: Vec<Holder<'t>> = Vec::new();
    for (holder, attribute, value) in &collect.unmapped {
        match holders.iter_mut().find(|h| h.0 == *holder) {
            Some(h) => h.1.push((attribute, value)),
            None => holders.push((holder, vec![(*attribute, *value)], Vec::new())),
        }
    }
    for (holder, child) in &collect.children {
        match holders.iter_mut().find(|h| h.0 == holder.name.as_str()) {
            Some(h) => h.2.push((holder, child)),
            None => holders.push((holder.name.as_str(), Vec::new(), vec![(holder, child)])),
        }
    }
    let (items, mut bytes) = (2usize.saturating_add(3).saturating_add(attrs.len().saturating_mul(2)), el.name.len());
    for a in attrs.iter() {
        bytes = bytes.saturating_add(a.name.len() + a.value.len());
    }
    (holders, items, bytes)
}

/// Charges the remainder, then writes its properties elements and children and binds its local names.
pub(super) fn write_holders<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    attrs: &Attrs<'t>,
    collect: &Collect<'t>,
    holders: Vec<Holder<'t>>,
    (mut items, mut bytes): (usize, usize),
) -> Result<RawElement, OdgError> {
    for (holder, pairs, children) in &holders {
        items = items.saturating_add(3).saturating_add(pairs.len().saturating_mul(2));
        bytes = bytes.saturating_add(holder.len());
        for (n, v) in pairs {
            bytes = bytes.saturating_add(n.len() + v.len());
        }
        for &(prefix, uri) in collect.declared.get(holder).into_iter().flatten() {
            items = items.saturating_add(2);
            bytes = bytes.saturating_add("xmlns".len() + usize::from(!prefix.is_empty()) + prefix.len() + uri.len());
        }
        for (_, child) in children {
            items = items.saturating_add(element_cost(child));
        }
    }
    for child in &collect.other {
        items = items.saturating_add(element_cost(child));
    }
    r.take_items(items)?;
    r.take_bytes(bytes)?;
    let mut children: Vec<RawNode> = Vec::new();
    for (holder, pairs, kids) in holders {
        let mut declarations = Vec::new();
        for &(prefix, uri) in collect.declared.get(holder).into_iter().flatten() {
            let name = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
            declarations.push((name, uri));
        }
        let own = RawAttrs::from_pairs(declarations.iter().map(|(k, v)| (k.as_str(), *v)).chain(pairs));
        let mut inner = Vec::with_capacity(kids.len());
        for group in kids.chunk_by(|a, b| std::ptr::eq(a.0, b.0)) {
            if let Some(&(source, _)) = group.first() {
                names.with_child_locals(source, |names| -> Result<(), OdgError> {
                    for (_, child) in group {
                        inner.push(RawNode::Element(raw_element_in(r, names, child)?));
                    }
                    Ok(())
                })?;
            }
        }
        children.push(RawNode::Element(RawElement { name: std::sync::Arc::from(holder), attrs: own, children: inner }));
    }
    for child in &collect.other {
        children.push(RawNode::Element(diacraft_sheetxml::passthrough::raw_element(child)));
    }
    let mut kept =
        RawElement { name: std::sync::Arc::from(el.name.as_str()), attrs: RawAttrs::from_pairs(attrs.iter().map(|a| (a.name, a.value))), children };
    elements::shapes::bind_locals(r, names, &mut kept)?;
    Ok(kept)
}
