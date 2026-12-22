//! What the document's containers hold that no field of the model reads (`docs/diacraft-format.md` 3.15, "What the containers hold that no field
//! reads"): `office:scripts`, a child of `office:body`, `office:drawing`, `office:master-styles` or a layer set that is not one this reader knows,
//! and the attributes of those containers. A master page that holds no shape is kept whole as a style of the family `master:master-page`
//! (`pages.rs`).
//!
//! A container's attributes are in `OdfDoc.roots` under `<part>/<element>/<element>`; a child is in `OdfDoc.kept`, whole, inside one element for each
//! container it stands in, nested from the root of its part, at the place of the children read before it, so that a writer puts it back where it was.
//! A flat drawing holds none of it: the read counts it and the open's note tells it (`container_markup`). **Cost**: each entry
//! is charged before it is made, by the items and bytes of the element kept ([`crate::read::elements::shapes::element_cost`]) and of the elements
//! round it.
mod link;

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Passthrough, RawAttrs, RawElement, RawNode};
use diacraft_sheetxml::passthrough::raw_element;

use crate::error::OdgError;
use crate::read::elements::shapes::element_cost;
use crate::read::{Reader, cost};
pub(crate) use link::Link;

/// Items an entry costs beside the element it holds: its place in the list and the allocation of its node.
const ENTRY: usize = 2;

/// Items an element round a kept child costs: the element, its name and its place in the one that holds it.
const WRAPPER: usize = 3;

/// What the read found that no field reads, to be put in the model when it is made.
#[derive(Default)]
pub(crate) struct Unread {
    nodes: Passthrough,
    roots: Vec<(Arc<str>, RawAttrs)>,
}

impl Unread {
    /// Puts what was found in the document's ODF data (already charged).
    pub(crate) fn put(self, slot: &mut diacraft_doc::OdfDoc) {
        if !self.nodes.is_empty() {
            slot.kept.kept = self.nodes;
        }
        // The parts' own roots are put first (`keep::apply`), and these come after them.
        slot.roots.extend(self.roots);
    }
}

/// Keeps `el`, a child of the container the `path` of links reaches (the first link is the root of its part), after `place` children the reader read. Charged first.
pub(crate) fn child(r: &mut Reader<'_>, path: &[Link<'_>], place: usize, el: &El) -> Result<(), OdgError> {
    let bytes =
        path.iter().fold(0usize, |sum, l| sum.saturating_add(l.name.len()).saturating_add(l.id.map_or(0, |(k, v)| k.len().saturating_add(v.len()))));
    let items = element_cost(el)
        .saturating_add(ENTRY)
        .saturating_add(path.len().saturating_mul(WRAPPER))
        .saturating_add(cost::text(bytes).div_ceil(crate::read::ITEM_BYTES));
    r.take_items(items)?;
    let mut node = RawNode::Element(raw_element(el));
    for link in path.iter().rev() {
        let attrs = link.id.map_or_else(RawAttrs::new, |(k, v)| RawAttrs::from_pairs([(k, v)]));
        node = RawNode::Element(RawElement { name: Arc::from(link.name), attrs, children: vec![node] });
    }
    r.unread.nodes.push(u32::try_from(place).unwrap_or(u32::MAX), node);
    Ok(())
}

/// Keeps the attributes of `el` (a container), under `key` in the roots, when it has any. Charged first.
pub(crate) fn attrs(r: &mut Reader<'_>, key: &str, el: &El) -> Result<(), OdgError> {
    if el.attrs.is_empty() {
        return Ok(());
    }
    let bytes = el.attrs.iter().fold(key.len(), |sum, (k, v)| sum.saturating_add(k.len()).saturating_add(v.len()));
    r.take_items(ENTRY.saturating_add(el.attrs.len().saturating_mul(2)).saturating_add(cost::text(bytes).div_ceil(crate::read::ITEM_BYTES)))?;
    r.unread.roots.push((Arc::from(key), RawAttrs::from_pairs(el.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str())))));
    Ok(())
}
