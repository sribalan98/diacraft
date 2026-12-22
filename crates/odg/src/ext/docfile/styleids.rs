//! The `ID`s of the style sheets that the document file restores (item 6).
//!
//! An `.odg` numbers its common styles by their places, and a VSDX file's style sheets have `ID`s with gaps, so the `style`
//! entry of a style sheet whose `ID` is not its place says its `ID` in `id`. [`restore`] gives the `ID`s back before the entries are read over the
//! sheets, and puts every link the markup gave through the same map: the first claim of an `ID` stands, and a style that claimed none keeps its place
//! or takes the next number past all that are held ([`number`]).
//!
//! **Cost.** A document file with no `id` costs nothing. Otherwise each entry with an `id` is an item, the index of the style sheets by name is made
//! once, and the walk of the shapes that maps their links ([`remap_shapes`]) is an item for each shape, as deep as [`diacraft_doc::MAX_SHAPE_DEPTH`],
//! made only when some `ID` is not its place.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Document, Links, MAX_SHAPE_DEPTH, ShapeList};
use diacraft_sheetxml::passthrough::canonical_u32;

use crate::error::OdgError;
use crate::ext::body::Sc;
use crate::read::Reader;

/// Gives each style sheet of `doc` the `ID` the document file `root` says (see the module documentation) and puts the links the markup gave through the same map. `remap` is false for the
/// document the writer reads a file it is about to write over (it holds the `ID`s already: nothing is mapped, and the same is charged). Gives the index of the styles by the name the file
/// holds them under when it was made (the entry loop uses it, and does not make it again), and `None` when no entry says an `ID`.
pub(super) fn restore(r: &mut Reader<'_>, doc: &mut Document, root: &El, remap: bool) -> Result<Option<HashMap<String, usize>>, OdgError> {
    let sc = Sc::empty().enter(root);
    let entries: Vec<&El> = root
        .children
        .iter()
        .filter_map(|n| match n {
            Node::El(child) if sc.enter(child).is(child, "style") && child.attr("id").is_some() => Some(child),
            _ => None,
        })
        .collect();
    if entries.is_empty() {
        return Ok(None);
    }
    r.take_items(entries.len())?;
    // The styles by the name the file holds them under, as the entry loop indexes them: made once, charged by the styles.
    r.take_items(doc.styles.len())?;
    let mut by_name: HashMap<String, usize> = HashMap::new();
    for (at, s) in doc.styles.iter().enumerate().skip(1) {
        if let Some(name) = s.name_u.as_deref() {
            by_name.entry(name.to_owned()).or_insert(at);
        }
    }
    // The claims, first come first served: the root holds 0.
    let mut claimed: HashSet<u32> = HashSet::from([0]);
    let mut wanted: HashMap<usize, u32> = HashMap::new();
    let mut ignored = 0u64;
    for entry in entries {
        let Some(at) = entry.attr("name").and_then(|name| by_name.get(name)).copied().filter(|_| entry.attr("root").is_none()) else { continue };
        let Some(id) = entry.attr("id").and_then(canonical_u32) else {
            ignored = ignored.saturating_add(1);
            continue;
        };
        if wanted.contains_key(&at) || !claimed.insert(id) {
            ignored = ignored.saturating_add(1);
            continue;
        }
        wanted.insert(at, id);
    }
    if ignored > 0 {
        r.warn_counted("diacraft_style_id_ignored", ignored, || {
            "DiaCraft's document file gives a style sheet an ID that is no number, or that another style sheet holds: it is ignored".to_owned()
        });
    }
    // The numbers: a style that claimed none keeps its place's number when it is free, else the next one past everything.
    let count = doc.styles.len();
    let ids = number(count, &wanted, &claimed).ok_or(OdgError::Limit { kind: crate::error::LimitKind::Styles, max: count as u64 })?;
    let moved = ids.iter().enumerate().any(|(at, id)| u32::try_from(at).ok() != Some(*id));
    if remap && moved {
        for (at, id) in ids.iter().enumerate() {
            if let Some(slot) = doc.styles.get_mut(at)
                && slot.id != *id
            {
                Arc::make_mut(slot).id = *id;
            }
        }
        for at in 0..count {
            let Some(slot) = doc.styles.get_mut(at) else { continue };
            let mapped = map_links(slot.sheet.links, &ids);
            if mapped != slot.sheet.links {
                Arc::make_mut(&mut Arc::make_mut(slot).sheet).links = mapped;
            }
        }
        r.take_items(doc.pages.len())?;
        for at in 0..doc.pages.len() {
            let Some(slot) = doc.pages.get_mut(at) else { continue };
            // A page that holds no shape is not unshared.
            if slot.shapes.is_empty() {
                continue;
            }
            remap_shapes(r, &mut Arc::make_mut(slot).shapes, &ids, 1)?;
        }
    }
    Ok(Some(by_name))
}

/// The `ID` of each of `count` style sheets, by place: the root's is 0, a style that claimed one (`wanted`, by place; the claims are distinct and `claimed` holds them and the root's 0) has it, and a style that
/// claimed none keeps the number of its place when no claim holds it and otherwise takes the next number past every claim and every place (and, when a claim of the greatest numbers leaves none
/// past it, the least number from the count of the style sheets up that nothing holds), so that **no two style sheets hold one `ID`**. `None` when the list cannot be allocated or no number is left. Integer
/// code, bounded by `count`.
fn number(count: usize, wanted: &HashMap<usize, u32>, claimed: &HashSet<u32>) -> Option<Vec<u32>> {
    let from = u32::try_from(count).unwrap_or(u32::MAX);
    // The numbers handed out past the claims, and the least number a style may be given when those run out.
    let mut up = claimed.iter().copied().max().map_or(Some(0), |m| m.checked_add(1)).map(|m| m.max(from));
    let mut low = from;
    let mut given: HashSet<u32> = HashSet::new();
    let mut ids: Vec<u32> = Vec::new();
    ids.try_reserve_exact(count).ok()?;
    for at in 0..count {
        let place = u32::try_from(at).unwrap_or(u32::MAX);
        let id = match wanted.get(&at) {
            Some(id) => *id,
            None if at == 0 || !claimed.contains(&place) => place,
            None => loop {
                let candidate = match up {
                    Some(n) => {
                        up = n.checked_add(1);
                        n
                    }
                    None => {
                        let n = low;
                        low = low.checked_add(1)?;
                        n
                    }
                };
                if !claimed.contains(&candidate) && given.insert(candidate) {
                    break candidate;
                }
            },
        };
        ids.push(id);
    }
    Some(ids)
}

/// `links` with each number a place of the file put through `ids` (the `ID` of the style at that place): a number that is no place is left as it is.
fn map_links(links: Links, ids: &[u32]) -> Links {
    let map = |link: Option<u32>| link.map(|place| usize::try_from(place).ok().and_then(|p| ids.get(p).copied()).unwrap_or(place));
    Links { line: map(links.line), fill: map(links.fill), text: map(links.text) }
}

/// Puts the links of the shapes of `list`, and of their members, through `ids`: one visit for each shape, charged, down to the depth a model keeps. A shape is unshared only when its links
/// change or it holds members to visit.
fn remap_shapes(r: &mut Reader<'_>, list: &mut ShapeList, ids: &[u32], depth: usize) -> Result<(), OdgError> {
    for at in 0..list.len() {
        r.take_items(1)?;
        let Some(slot) = list.get_mut(at) else { continue };
        let mapped = map_links(slot.sheet.links, ids);
        let descend = !slot.children.is_empty() && depth < MAX_SHAPE_DEPTH;
        if mapped == slot.sheet.links && !descend {
            continue;
        }
        let shape = Arc::make_mut(slot);
        if mapped != shape.sheet.links {
            Arc::make_mut(&mut shape.sheet).links = mapped;
        }
        if descend {
            remap_shapes(r, &mut shape.children, ids, depth.saturating_add(1))?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/styleids/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/ext/docfile/styleids/kani_proofs.rs"]
mod kani_proofs;
