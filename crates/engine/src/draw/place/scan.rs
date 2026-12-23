//! One walk of a page for the commands that take many shape `ID`s: the clipboard commands and group and ungroup, and every command that finds the shapes it names
//! ([`find_named`] and [`Named`], the format, arrange, move, delete, snap, Change Shape and callout commands among them).
//!
//! **Why.** `Document::find_shape` walks the page from the top for each `ID` it is asked for, so a command that looks up N shapes on a page of M
//! costs N times M node visits (4,096 ids on a page near the cap of a million shapes is about 4e9). The commands here walk the page once
//! ([`scan`]), note the first shape in document order with each `ID` asked for (the one `find_shape` would give), the highest `ID` and the number of
//! shapes, and work from that. The walk is charged one node budget for the call: [`MAX_SHAPES_PER_PAGE`] nodes and no more.

mod named;

pub(crate) use named::Named;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, ShapeList, ShapeRef};
use diacraft_sort::SharedSort as _;

use crate::draw::Problem;

/// What one walk of a page found.
#[derive(Debug, Default)]
pub(crate) struct Scan {
    /// The first shape (document order, a group before its members) with each wanted `ID`.
    pub found: HashMap<u32, ShapeRef>,
    /// The highest `ID` on the page, nested shapes counted.
    pub highest: u32,
    /// How many shapes the page holds, nested ones counted.
    pub count: usize,
}

/// Shapes of a page found by their `ID`s in walks of it ([`scan`]), and every `ID` looked for, found or not, so that an `ID` is looked for once: the
/// settling of an edit looks up the shapes it changed, the connectors glued to them and the shapes those are glued to, in a walk or two of the page in
/// all and not a search each (a guide that carries a thousand shapes would make a thousand searches of the page).
#[derive(Debug, Default)]
pub(crate) struct Located {
    paths: HashMap<u32, ShapeRef>,
    looked: HashSet<u32>,
}

impl Located {
    /// Where the shape with `id` is (the first in document order, as `Document::find_shape` gives it), if it was looked for and found.
    pub(crate) fn get(&self, id: &u32) -> Option<&ShapeRef> {
        self.paths.get(id)
    }

    /// Looks for those of `ids` not looked for yet, in one walk of the page; none when every one was.
    pub(crate) fn find(&mut self, doc: &Document, page: u32, ids: impl IntoIterator<Item = u32>) -> Result<(), Problem> {
        let wanted: HashSet<u32> = ids.into_iter().filter(|id| !self.looked.contains(id)).collect();
        if wanted.is_empty() {
            return Ok(());
        }
        let found = scan(doc, page, &wanted)?.found;
        self.looked.extend(wanted);
        self.paths.extend(found);
        Ok(())
    }
}

/// Walks page `page` once, depth first in document order (the order of `Document::find_shape`), noting the shapes with the `ID`s in `wanted`, the
/// highest `ID` and the count. Iterative, no deeper than the model allows, and at most [`MAX_SHAPES_PER_PAGE`] nodes: a page with more is an
/// error and not a long walk.
pub(crate) fn scan(doc: &Document, page: u32, wanted: &HashSet<u32>) -> Result<Scan, Problem> {
    scan_where(doc, page, |id| wanted.contains(&id), None)
}

/// The first shape (document order, a group before its members) with each `ID` of `wanted`, found in **one walk of the page that stops at the last of them**: what a command that is
/// given the `ID`s of many shapes asks for them once, where a search by `Document::find_shape` for each walks the page from the top for each (4,096 names on a page
/// of 30,000 shapes would be 60 million visits). An `ID` not on the page is left out of the answer, and the walk then goes to the end of the page, no further than [`MAX_SHAPES_PER_PAGE`]
/// nodes. Nothing is walked for no `ID` (the page is not even looked for). The highest `ID` and the count of a [`Scan`] are not asked for here, so the walk does not go on for them.
pub fn find_named(doc: &Document, page: u32, wanted: &HashSet<u32>) -> Result<HashMap<u32, ShapeRef>, Problem> {
    if wanted.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(scan_where(doc, page, |id| wanted.contains(&id), Some(wanted.len()))?.found)
}

/// Every shape of a page, found by its `ID` in one walk of it ([`scan`] with every `ID` wanted): what a walk that goes on from shape to shape asks once, where a [`scan`] for each round would walk the page again.
pub(crate) fn scan_every(doc: &Document, page: u32) -> Result<HashMap<u32, ShapeRef>, Problem> {
    Ok(scan_where(doc, page, |_| true, None)?.found)
}

/// [`scan`] for the shapes whose `ID` `wanted` says yes to. With `stop_at`, the walk ends as soon as that many `ID`s have been found, and the `highest` and the `count` of what it
/// returns are of the part walked.
fn scan_where(doc: &Document, page: u32, wanted: impl Fn(u32) -> bool, stop_at: Option<usize>) -> Result<Scan, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let mut out = Scan::default();
    // The nodes walked, markers with the shapes: what the walk is bounded by.
    let mut walked = 0_usize;
    // The list being walked and the place of the next shape in it, one frame for each level.
    let mut stack: Vec<(&ShapeList, usize)> = vec![(top, 0)];
    let mut path: Vec<u32> = Vec::new();
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        walked = walked.saturating_add(1);
        crate::tally::draw::node_walked();
        if walked > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        // A deleted-member marker is no shape: not counted, not found, and its `ID` keeps none from a new shape.
        if !shape.del {
            out.count = out.count.saturating_add(1);
            out.highest = out.highest.max(shape.id);
        }
        let depth = stack.len();
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        if !shape.del && wanted(shape.id) && !out.found.contains_key(&shape.id) {
            out.found.insert(shape.id, ShapeRef { owner: Owner::Page(page), path: path.clone() });
            if stop_at.is_some_and(|n| out.found.len() >= n) {
                return Ok(out);
            }
        }
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    Ok(out)
}

/// The page a command about shapes works on: the one named, else the first page that holds every one of `ids` (found with one walk of a page for
/// all of them, where `Document::find_shape` is asked once for each), else the first page that is not a background ([`Document::first_foreground_page`]). `None` for a document with no pages.
/// **The pages are looked at in the order they are numbered** ([`Document::numbered_pages`]): the pages that are not backgrounds, then the backgrounds, as the tabs show them.
/// A shape's `ID` is its page's own, so a background page and another may both have a shape 1, and a file lists its background pages first: a search in the model's order would take the
/// background's shape for the one a person means.
pub fn page_holding(doc: &Document, named: Option<u32>, ids: &[u32]) -> Option<u32> {
    if named.is_some() {
        return named;
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    if !wanted.is_empty() {
        for page in doc.numbered_pages() {
            if find_named(doc, page.id, &wanted).is_ok_and(|found| found.len() == wanted.len()) {
                return Some(page.id);
            }
        }
    }
    doc.first_foreground_page().map(|p| p.id)
}

/// The `ID`s named, each once, in the order they are named.
pub(crate) fn distinct(ids: &[u32]) -> Vec<u32> {
    let mut seen: HashSet<u32> = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

/// The shapes named by `ids` on a page, each once, in document order: the path to each. Every `ID` must be on the page.
pub(crate) fn named(doc: &Document, page: u32, ids: &[u32]) -> Result<(Scan, Vec<(u32, ShapeRef)>), Problem> {
    let ids = distinct(ids);
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let scan = scan(doc, page, &wanted)?;
    let mut shapes: Vec<(u32, ShapeRef)> = Vec::with_capacity(ids.len());
    for id in ids {
        let at = scan.found.get(&id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
        shapes.push((id, at.clone()));
    }
    shapes.shared_sort_by(|a, b| a.1.path.cmp(&b.1.path));
    Ok((scan, shapes))
}

/// The shapes of `shapes` (in document order, as [`named()`] gives them) that are not inside another of them. A group that is moved, copied or
/// ungrouped takes its members with it, so a member named with its group is left to the group.
pub(crate) fn outermost(shapes: Vec<(u32, ShapeRef)>) -> Vec<(u32, ShapeRef)> {
    let mut kept: Vec<(u32, ShapeRef)> = Vec::with_capacity(shapes.len());
    for (id, at) in shapes {
        // In document order a shape's members follow it directly, so the last one kept is the only one that can hold this one.
        if kept.last().is_some_and(|(_, last)| at.path.len() > last.path.len() && at.path.starts_with(&last.path)) {
            continue;
        }
        kept.push((id, at));
    }
    kept
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/scan/tests.rs"]
mod tests;
