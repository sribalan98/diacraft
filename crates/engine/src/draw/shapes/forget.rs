//! What a delete takes out of a page besides the shapes themselves: the callouts and the data graphics that go with them, the comments on them and their links to data, the ends of connectors
//! glued to them (each becomes a plain point where it was), what is held to them, the ties of containers, lists and callouts that name them, and the
//! `Connect` rows that name them. [`forget`] is the part of a delete that
//! `delete_shapes` and the rest of the deletes share; an Update of a master that takes members away from instances does the same for them ([`forget_members`]), so that nothing names a shape that is gone.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use diacraft_doc::{Connects, Document, Owner, ShapeRef};
use diacraft_sort::SharedSort as _;

use crate::draw::data_graphic::Going;
use crate::draw::shapes::{end_cells, named_by, remove_at, subtree_ids, unglue_connectors};
use crate::draw::{Problem, page_mut, scan, shape_mut, write_cells};

/// What a delete forgot of the shapes that go.
pub(in crate::draw) struct Forgotten {
    /// The `ID`s of everything that goes: the shapes named, what is inside them, and the callouts and data graphics that go with them.
    pub gone: BTreeSet<u32>,
    /// The connectors that had an end glued to a shape that goes: each such end is a plain point where it was.
    pub unglued: Vec<u32>,
    /// How many ends of connectors came off.
    pub ends: usize,
}

/// What the members an Update takes away took with them from one page.
pub(crate) struct Leaving {
    /// The `ID`s of the callouts and data graphics that go with the members, which are shapes of the page that stay until [`take_out_found`] takes them out.
    pub extra: BTreeSet<u32>,
    /// The connectors that had an end glued to a member that goes.
    pub unglued: Vec<u32>,
    /// How many ends of connectors came off.
    pub ends: usize,
    /// The `ID`s of everything that goes with the members: the members and what is inside them (but not what stays), the callouts and the data graphics.
    pub gone: BTreeSet<u32>,
}

/// How many ends of connectors outside `gone` are glued to a shape inside it: the two rows of one end are one end.
fn glued_ends(doc: &Document, page: u32, gone: &BTreeSet<u32>) -> usize {
    let Some(held) = doc.page(page) else { return 0 };
    let ends: HashSet<(u32, &str)> = held
        .connects
        .iter()
        .filter(|c| gone.contains(&c.to_sheet) && !gone.contains(&c.from_sheet))
        .filter_map(|c| Some((c.from_sheet, end_cells(c.from_cell.as_deref())?.0)))
        .collect();
    ends.len()
}

/// The data graphics that show a shape in `gone` and go with it, but not one that is itself a shape in `stays`.
fn graphics_going(doc: &Document, page: u32, gone: &BTreeSet<u32>, stays: &BTreeSet<u32>) -> Result<Going, Problem> {
    let mut going = crate::draw::data_graphic::delete_extra(doc, page, gone)?;
    if stays.is_empty() {
        return Ok(going);
    }
    let shape_at = |path: &Vec<u32>| doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.clone() });
    going.paths.retain(|path| shape_at(path).is_none_or(|shape| !stays.contains(&shape.id)));
    going.gone = going.paths.iter().filter_map(shape_at).flat_map(|shape| subtree_ids(shape)).collect();
    Ok(going)
}

/// The `ID`s of the shapes of page `page` at `paths`.
fn ids_at(doc: &Document, page: u32, paths: &[Vec<u32>]) -> Vec<u32> {
    paths.iter().filter_map(|path| doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.clone() }).map(|shape| shape.id)).collect()
}

/// Forgets what names the shapes at `paths` (whose `ID`s, and those of everything inside them, are `gone`) before they are taken out: the callouts tied to them when `callouts` is set,
/// the data graphics that show them, the comments on them and their links to data, the ends glued to them, what is held to them and their `Connect` rows. The callouts and the
/// data graphics that go with them are added to `paths` after the shapes named, and their `ID`s to `gone` in the answer. The shapes are not taken out.
pub(in crate::draw) fn forget(
    doc: &mut Document,
    page: u32,
    paths: &mut Vec<Vec<u32>>,
    gone: &BTreeSet<u32>,
    callouts: bool,
) -> Result<Forgotten, Problem> {
    forget_but(doc, page, paths, (gone, &BTreeSet::new()), callouts)
}

/// [`forget`] where some of what is inside the shapes at `paths` stays: the shapes in `stays` are not in `gone`, and what is looked for under `paths` leaves them out (the callouts tied to them,
/// the data graphics that are themselves one of them), so that nothing that names one of them is forgotten.
fn forget_but(
    doc: &mut Document,
    page: u32,
    paths: &mut Vec<Vec<u32>>,
    (gone, stays): (&BTreeSet<u32>, &BTreeSet<u32>),
    callouts: bool,
) -> Result<Forgotten, Problem> {
    let mut gone = gone.clone();
    let mut writes = Vec::new();
    if callouts {
        let (extra, kept) = crate::draw::callouts::staying::delete_extra_held(doc, page, paths, &gone, stays)?;
        // A callout on a locked layer is not deleted with the shape it is tied to.
        let going = extra.paths.iter().filter_map(|path| {
            let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
            doc.shape(&at).map(|s| (s.id, at, &**s))
        });
        crate::draw::layers::refuse_locked_followers(doc, page, going, "deleted")?;
        // Nor is one that holds a shape on a locked layer, and one that stays is not on a locked layer either: it loses its tie, which writes it.
        crate::draw::layers::refuse_locked_in_group(doc, page, &ids_at(doc, page, &extra.paths), "deleted")?;
        let staying: Vec<u32> = kept.iter().map(|(id, _)| *id).collect();
        crate::draw::layers::refuse_locked(doc, page, &staying)?;
        if !extra.paths.is_empty() {
            gone.extend(extra.gone.iter().copied());
        }
        paths.extend(extra.paths);
        writes = extra.writes;
    }
    // The data graphics that show a shape that goes go with it (`data_graphic`), or they would show nothing.
    let graphics = graphics_going(doc, page, &gone, stays)?;
    if !graphics.paths.is_empty() {
        crate::draw::data_graphic::host::locked::refuse_locked_going(doc, page, &ids_at(doc, page, &graphics.paths))?;
        gone.extend(graphics.gone.iter().copied());
        paths.extend(graphics.paths);
    }
    if !writes.is_empty() {
        write_cells(doc, writes)?;
    }
    // **A `Connect` row, a glued end and a hold name a shape by its `ID`, and an `ID` finds the first shape that has it** (document order): on a page that
    // repeats an `ID` (a file may keep a deleted shape beside a live one of its `ID`), an `ID` of the shapes taken out whose first shape stays
    // names that shape, and what names it is left as it is. One walk of the page.
    let named = named_by(doc, page, paths, &gone)?;
    // The comments on the shapes that go go with them, and the replies to those: a drawing with none is not touched.
    if !doc.comments.is_empty() {
        doc.comments.remove_shapes(page, &named);
    }
    // And their links to data, in this same step.
    crate::draw::data_linking::forget_shapes(doc, page, &named);
    let ends = glued_ends(doc, page, &named);
    let unglued = unglue_connectors(doc, page, &named)?;
    // A shape held to a shape that goes (a guide, or whatever a file's alignment cells name) stays where it is, released, so that no formula names it;
    // its rows go below.
    let (named_ids, gone_ids): (HashSet<u32>, HashSet<u32>) = (named.iter().copied().collect(), gone.iter().copied().collect());
    crate::snap::hold::release_holders(doc, page, &named_ids, &gone_ids)?;
    // No container, member or callout keeps a tie to a shape that is gone, so that a new shape given its `ID` is not a member of anything.
    crate::draw::container::release(doc, page, &named)?;
    if let Some(p) = page_mut(doc, page) {
        let kept = p.connects.iter().filter(|c| !named.contains(&c.to_sheet) && !named.contains(&c.from_sheet)).cloned().collect();
        p.connects = Connects::from_vec(kept);
    }
    Ok(Forgotten { gone, unglued, ends })
}

/// Forgets what names the members at `paths` of page `page` and everything inside them, as a delete does, for an Update that is about to take them out of their instances, except what names a
/// shape in `stays`: a member that is inside one that goes and is still in the new list of its instance stays, and so does what names it. The members stay where they are: the caller writes the
/// instances after this.
pub(crate) fn forget_members(doc: &mut Document, page: u32, mut paths: Vec<Vec<u32>>, stays: &BTreeSet<u32>) -> Result<Leaving, Problem> {
    let at = |path: &[u32]| ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
    let mut gone: BTreeSet<u32> = BTreeSet::new();
    for path in &paths {
        if let Some(shape) = doc.shape(&at(path.as_slice())) {
            gone.extend(subtree_ids(shape).into_iter().filter(|id| !stays.contains(id)));
        }
    }
    let named = paths.len();
    let forgotten = forget_but(doc, page, &mut paths, (&gone, stays), true)?;
    let extra = paths.get(named..).unwrap_or_default().iter().filter_map(|path| doc.shape(&at(path.as_slice())).map(|shape| shape.id)).collect();
    Ok(Leaving { extra, unglued: forgotten.unglued, ends: forgotten.ends, gone: forgotten.gone })
}

/// Takes out of page `page` the shapes with the `ID`s `ids`, each found by its `ID` in one walk of the page, the later ones and the deeper ones first.
pub(crate) fn take_out_found(doc: &mut Document, page: u32, ids: &BTreeSet<u32>) -> Result<(), Problem> {
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found = scan::find_named(doc, page, &wanted)?;
    let mut paths: Vec<Vec<u32>> = found.into_values().map(|at| at.path).collect();
    paths.shared_sort_by(|a, b| b.cmp(a));
    paths.dedup();
    for path in &paths {
        remove_at(doc, page, path);
    }
    Ok(())
}

/// Takes out the shapes at `paths`, taking every listed place of one parent out in one pass, the deeper and later parents first.
pub(super) fn remove_paths(doc: &mut Document, page: u32, mut paths: Vec<Vec<u32>>) {
    paths.shared_sort_by(|a, b| b.cmp(a));
    paths.dedup();
    let mut by_parent: BTreeMap<Vec<u32>, Vec<usize>> = BTreeMap::new();
    for path in paths {
        if let Some((last, parent)) = path.split_last()
            && let Ok(last) = usize::try_from(*last)
        {
            by_parent.entry(parent.to_vec()).or_default().push(last);
        }
    }
    for (parent, gone) in by_parent.into_iter().rev() {
        if parent.is_empty() {
            if let Some(p) = page_mut(doc, page) {
                p.remove_shapes(&gone);
            }
        } else if let Some(shape) = shape_mut(doc, page, &parent) {
            shape.remove_members(&gone);
        }
    }
}
