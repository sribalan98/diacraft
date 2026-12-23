//! The phases of the swap of marked library shapes.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Owner, Shape, ShapeRef};
use diacraft_mxfile::Report;

use crate::draw::Reader;
use crate::draw::page_index::{InUse, KeptPageIndex};

use super::alike::Alike;
use super::{
    Mark, Marks, Pending, Prepared, Settled, back_to_stand_ins, connection, glued_rows, instance, navigate, page_mut, paint_parts, put_rows, reglue,
    settle, share_alike, strip_marks,
};

/// The marks of a drawing by the master they name and the page they are on.
type Uses = Vec<BTreeMap<usize, u64>>;

/// The rows each marked shape of a page is glued to, by the page and shape.
type Glued = HashMap<(usize, u32), HashSet<u32>>;

/// The shapes that stayed stand-ins, by their key in the mark table.
type Failed = HashMap<usize, u64>;

/// The rows that move on each page, by shape id and old row to new.
type Moves = HashMap<usize, HashMap<u32, HashMap<u32, u32>>>;

/// The marks of a drawing by the master they name, each master by the pages its shapes are on and how many.
pub(super) fn uses_by_target(marks: &Marks) -> Uses {
    let mut uses = vec![BTreeMap::new(); marks.targets.len()];
    for mark in &marks.list {
        if let Some(on) = uses.get_mut(mark.target) {
            let count: &mut u64 = on.entry(mark.page).or_default();
            *count = count.saturating_add(1);
        }
    }
    uses
}

/// The rows each marked shape of a page is glued to, grouping marks by page once.
pub(super) fn glued_rows_by_page(doc: &Document, marks: &[Mark]) -> Glued {
    let mut glued: Glued = HashMap::new();
    let mut by_page: BTreeMap<usize, Vec<&Mark>> = BTreeMap::new();
    for mark in marks {
        by_page.entry(mark.page).or_default().push(mark);
    }
    for (page, on_page) in by_page {
        let ids: HashSet<u32> = on_page.iter().map(|mark| mark.id).collect();
        if let Some(part) = doc.pages.get(page) {
            for (id, rows) in glued_rows(part, &ids) {
                glued.insert((page, id), rows);
            }
        }
    }
    glued
}

/// Swaps each marked shape, counting the shapes that stay stand-ins and those whose rows wait for the second part.
pub(super) fn swap_each(doc: &mut Document, marks: &Marks, masters: &[Option<Prepared>], glued: &Glued) -> (Failed, Vec<Pending>) {
    let none = HashSet::new();
    let mut failed = Failed::new();
    let mut pending = Vec::new();
    for (at, mark) in marks.list.iter().enumerate() {
        let Some(part) = page_mut(doc, mark.page) else { continue };
        let Some(slot) = navigate(&mut part.shapes, &mark.path) else { continue };
        let stand_in: &Shape = slot;
        let made = masters.get(mark.target).and_then(Option::as_ref).and_then(|master| Some((master, instance(stand_in, mark, master)?)));
        let Some((master, (mut shape, own))) = made else {
            // The shape stays the stand-in it was.
            let mut shape = (**slot).clone();
            strip_marks(Arc::make_mut(&mut shape.sheet));
            *slot = Arc::new(shape);
            *failed.entry(mark.key).or_default() += 1;
            continue;
        };
        let rows = glued.get(&(mark.page, mark.id)).unwrap_or(&none);
        let waits = connection(Arc::make_mut(&mut shape.sheet), mark, master, rows);
        *slot = Arc::new(shape);
        if waits {
            pending.push(Pending { mark: at, own });
        }
    }
    (failed, pending)
}

/// Settles the rows of the shapes whose standard rows are glued to or added for, in one reader of the drawing.
pub(super) fn settle_pending(doc: &mut Document, marks: &Marks, masters: &[Option<Prepared>], glued: &Glued, pending: &[Pending], moves: &mut Moves) {
    if pending.is_empty() {
        return;
    }
    let none = HashSet::new();
    let decided: Vec<Settled> = {
        let reader = Reader::new(doc);
        pending
            .iter()
            .filter_map(|p| {
                let mark = marks.list.get(p.mark)?;
                let master = masters.get(mark.target).and_then(Option::as_ref)?;
                let part = doc.pages.get(mark.page)?;
                let at = ShapeRef { owner: Owner::Page(part.id), path: mark.path.clone() };
                let theirs: Vec<(u32, (f64, f64))> = reader.connection_points(&at).into_iter().map(|c| (c.index, (c.x, c.y))).collect();
                let places: Vec<(f64, f64)> = p.own.iter().map(|o| reader.to_page(&at, o.at)).collect();
                let used = glued.get(&(mark.page, mark.id)).unwrap_or(&none);
                let free = master.rows.iter().copied().max().map_or(0, |highest| highest.saturating_add(1));
                let (rows, shifts) = settle(&p.own, used, &theirs, &places, free);
                Some((p.mark, rows, shifts))
            })
            .collect()
    };
    for (at, rows, shifts) in decided {
        let Some(mark) = marks.list.get(at) else { continue };
        put_rows(doc, mark.page, &mark.path, rows);
        moves.entry(mark.page).or_default().insert(mark.id, shifts);
    }
}

/// Moves the connectors' glue on every page whose rows moved.
pub(super) fn reglue_pages(doc: &mut Document, moves: Moves) {
    for (page, shifts) in moves {
        let shifts: HashMap<u32, HashMap<u32, u32>> = shifts.into_iter().filter(|(_, m)| m.iter().any(|(old, new)| old != new)).collect();
        if shifts.is_empty() {
            continue;
        }
        if let Some(part) = page_mut(doc, page) {
            reglue(part, &shifts);
        }
    }
}

/// Counts the shapes that stayed stand-ins as stand-ins, and no longer as drawn.
pub(super) fn recount_stand_ins(report: &mut Report, marks: &Marks, failed: Failed) {
    let mut again: Vec<(usize, u64)> = failed.into_iter().collect();
    again.sort_unstable();
    for (key, n) in again {
        if let Some((key, name)) = marks.keys.get(key) {
            back_to_stand_ins(report, key, name, n);
        }
    }
}

/// Gives the members of each instance of a master that is a group their sections and paint.
pub(super) fn attach_members(doc: &mut Document, marks: &Marks, masters: &[Option<Prepared>]) {
    let kept = KeptPageIndex::default();
    let _pages_in_use = InUse::enter(&kept);
    let mut alike = Alike::default();
    for (mark, master) in marks.list.iter().filter_map(|m| masters.get(m.target).and_then(Option::as_ref).map(|p| (m, p))).filter(|(_, p)| p.grouped)
    {
        let Some(page) = doc.pages.get(mark.page).map(|p| p.id) else { continue };
        // A refusal leaves the instance without its members listed, which the resolver and the renderer take from the master.
        crate::stencil::attach_members(doc, page, mark.id, master.id, 0).ok();
        paint_parts(doc, mark, master);
        share_alike(doc, mark, master.id, &mut alike);
    }
}
