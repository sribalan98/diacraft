//! What the instances of a master take from it when it is put back: the members they list and their kind. Every count is made before anything is
//! written, and an update past a cap changes nothing.
//!
//! **Members.** An instance of a master of one shape lists a member for each descendant of that shape; one of a master of several shapes is a group
//! listing a member for each of them and their descendants. A member stands for its master shape by `MasterShape`. After an update **a member is
//! found by the shape it stands for, wherever it stood, and keeps what it holds**; a member for a new shape is made with an `ID` of its own and no
//! cell, as a drop makes one; a member whose shape is gone is dropped with what it held ([`Departing`]); one that stands for nothing (a shape put in
//! the group by hand) stays with the member it was in, or at the end. **A member with a `Master` of its own stands for nothing of this master**, as
//! the resolver reads it: it stays with all it holds, and nothing inside it is looked at. Where two members stand for one shape, the first live one
//! in document order is the one, and a deleted-member marker only when no live member is, so a member the person deleted is not given back.

mod change;
mod changes;
mod layout;
mod located;
mod plan;

pub(super) use change::Change;
pub(super) use changes::Changes;
pub(super) use layout::Layout;
pub(super) use located::Located;
pub(super) use plan::Plan;

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Master, Page, Shape, ShapeList, ShapeRef, ShapeType};

use super::UpdateCaps;
use super::open::title_of;
use crate::draw::{Problem, shape_mut};
use crate::stencil::MAX_LISTED_MEMBERS;
use crate::stencil::document_stencil::MAX_SCANNED_SHAPES;

/// The words of an update when an instance of the master holds another instance of it.
pub(super) const NESTED: &str = "An instance of this master holds another instance of it: take one out of the other, then update.";

/// The kinds of the shapes of the old master, by `ID`: the most shapes read.
const MOST_KINDS: usize = MAX_LISTED_MEMBERS * 2;

/// The members of an instance that an update takes away, and the ones inside them that it does not.
#[derive(Debug, Default)]
struct Departing {
    /// The places, from the instance, of the outermost old members whose `ID` is not in the new list, in document order.
    paths: Vec<Vec<u32>>,
    /// The `ID`s of the members inside those that are in the new list: they stay on the page, one level up or where the master has them now, and nothing that names them is forgotten.
    stays: Vec<u32>,
}

/// The instances found so far and the shapes read to find them.
#[derive(Default)]
struct Walk {
    found: Vec<Located>,
    read: usize,
}

/// The members of an instance as they are made again, and how many it adds and takes away.
struct Rebuilt {
    list: ShapeList,
    added: usize,
    removed: usize,
    /// The old members that are not in `list`, and the ones inside them that are.
    leaving: Departing,
}

/// The state of one rebuilding of an instance's members.
struct Build<'a> {
    /// The members of the instance now, by the shape they stand for.
    by_id: HashMap<u32, Arc<Shape>>,
    /// The kinds the old master's shapes had.
    kinds: &'a HashMap<u32, ShapeType>,
    /// The `ID` the next new member is given.
    next: u32,
    added: usize,
}

/// How a page's `ID`s and shapes stand while the instances are planned.
struct Start {
    first: u32,
    next: u32,
    count: usize,
}

/// A shape of an instance that stands for a shape of the master.
pub(super) struct Stands {
    pub at: ShapeRef,
    pub id: u32,
    pub stands_for: u32,
}

impl Build<'_> {
    /// Notes each member of `old`, at any depth and in document order, that stands for a shape, and goes nowhere into a member of another scope ([`foreign`]).
    fn collect(&mut self, old: &ShapeList) {
        let mut stack: Vec<(&ShapeList, usize)> = vec![(old, 0)];
        while let Some(frame) = stack.last_mut() {
            let (list, at) = *frame;
            let Some(member) = list.get(at) else {
                stack.pop();
                continue;
            };
            frame.1 = at.saturating_add(1);
            if foreign(member) {
                continue;
            }
            if let Some(id) = member.master_shape {
                self.note(id, member);
            }
            if stack.len() < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                stack.push((&member.children, 0));
            }
        }
    }

    /// Notes `member` as the one that stands for the master shape `id`: the first live one, and a deleted-member marker only while no live member has been found.
    fn note(&mut self, id: u32, member: &Arc<Shape>) {
        match self.by_id.entry(id) {
            Entry::Vacant(slot) => {
                slot.insert(Arc::clone(member));
            }
            Entry::Occupied(mut slot) => {
                if slot.get().del && !member.del {
                    *slot.get_mut() = Arc::clone(member);
                }
            }
        }
    }

    /// The kind a member that stands for `shape` has: the master shape's now when it had the master shape's before.
    fn kind_of(&self, member: &Shape, shape: &Shape) -> ShapeType {
        if self.kinds.get(&shape.id) == Some(&member.kind) { shape.kind.clone() } else { member.kind.clone() }
    }

    fn take_id(&mut self) -> Result<u32, Problem> {
        let id = self.next;
        self.next = id.checked_add(1).ok_or_else(|| Problem::failed("No shape ids are left on the page: nothing was changed."))?;
        Ok(id)
    }

    /// The members for the live shapes of `source`.
    fn list(&mut self, source: &ShapeList, depth: usize) -> Result<Vec<Arc<Shape>>, Problem> {
        let mut out = Vec::with_capacity(source.len());
        for shape in source.iter().filter(|s| !s.del) {
            let kept = self.by_id.remove(&shape.id);
            let below = if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() { self.list(&shape.children, depth + 1)? } else { Vec::new() };
            let member = match kept {
                Some(old) => {
                    let own = old.children.iter().filter(|c| stands_for(c).is_none()).cloned();
                    let children: Vec<Arc<Shape>> = below.into_iter().chain(own).collect();
                    let mut member = Shape::clone(&old);
                    member.kind = self.kind_of(&old, shape);
                    member.edit_members(|members| *members = ShapeList::from_vec(children));
                    member
                }
                None => {
                    let id = self.take_id()?;
                    self.added = self.added.saturating_add(1);
                    Shape { id, kind: shape.kind.clone(), master_shape: Some(shape.id), children: ShapeList::from_vec(below), ..Shape::default() }
                }
            };
            out.push(Arc::new(member));
        }
        Ok(out)
    }
}

/// The refusal of an update past a cap, in the words of the limits: it names the master.
pub(super) fn too_many(master: &Master) -> Problem {
    Problem::failed(format!("Updating {} would change too many shapes at once: nothing was changed.", title_of(master)))
}

/// Whether a member of an instance has a `Master` of its own: it is a shape of another scope, which an update leaves as it is, with nothing inside it looked at.
fn foreign(member: &Shape) -> bool {
    member.master.is_some()
}

/// The shape of the master that a member of an instance stands for, if it stands for one: not one with a `Master` of its own ([`foreign`]).
fn stands_for(member: &Shape) -> Option<u32> {
    if foreign(member) { None } else { member.master_shape }
}

/// The `ID`s of the shapes of `list`, at any depth.
fn ids_in(list: &ShapeList) -> HashSet<u32> {
    let mut ids = HashSet::new();
    let mut work: Vec<(&ShapeList, usize)> = vec![(list, 1)];
    while let Some((list, depth)) = work.pop() {
        for member in list.iter() {
            ids.insert(member.id);
            if depth < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                work.push((&member.children, depth + 1));
            }
        }
    }
    ids
}

/// The `ID`s of the shapes inside `member`, at any depth, that are in `kept`.
fn stays_in(member: &Shape, kept: &HashSet<u32>, out: &mut Vec<u32>) {
    let mut work: Vec<(&ShapeList, usize)> = vec![(&member.children, 1)];
    while let Some((list, depth)) = work.pop() {
        for inside in list.iter() {
            if kept.contains(&inside.id) {
                out.push(inside.id);
            }
            if depth < MAX_SHAPE_DEPTH && !inside.children.is_empty() {
                work.push((&inside.children, depth + 1));
            }
        }
    }
}

/// What an update takes away of `old`: the outermost members whose `ID` is not in `kept`, by their places from the instance, in document order, and the members inside them that are in `kept`.
/// Only the outermost are listed, since the members inside one go with it, except those that stay.
fn leaving_of(old: &ShapeList, kept: &HashSet<u32>) -> Departing {
    let mut out = Departing::default();
    let mut stack: Vec<(&ShapeList, usize)> = vec![(old, 0)];
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(member) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        if !kept.contains(&member.id) {
            out.paths.push(stack.iter().map(|(_, next)| u32::try_from(next.saturating_sub(1)).unwrap_or(u32::MAX)).collect());
            stays_in(member, kept, &mut out.stays);
        } else if stack.len() < MAX_SHAPE_DEPTH && !member.children.is_empty() {
            stack.push((&member.children, 0));
        }
    }
    out
}

/// How many live shapes `list` holds, nested ones counted, counted no further than `cap + 1`.
fn count(list: &ShapeList, cap: usize) -> usize {
    let mut counted = 0_usize;
    let mut work: Vec<(&ShapeList, usize)> = vec![(list, 1)];
    while let Some((list, depth)) = work.pop() {
        counted = counted.saturating_add(list.iter().filter(|c| !c.del).count());
        if counted > cap {
            return counted;
        }
        if depth < MAX_SHAPE_DEPTH {
            work.extend(list.iter().filter(|c| !c.del && !c.children.is_empty()).map(|c| (&c.children, depth + 1)));
        }
    }
    counted
}

/// The kinds of the shapes of a master, by `ID`, the first of an `ID` counted, for the shapes of the first [`MOST_KINDS`].
fn kinds_of(shapes: &ShapeList) -> HashMap<u32, ShapeType> {
    let mut kinds = HashMap::new();
    let mut work: Vec<(&ShapeList, usize)> = vec![(shapes, 1)];
    while let Some((list, depth)) = work.pop() {
        for shape in list.iter().filter(|s| !s.del) {
            if kinds.len() >= MOST_KINDS {
                return kinds;
            }
            kinds.entry(shape.id).or_insert_with(|| shape.kind.clone());
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                work.push((&shape.children, depth + 1));
            }
        }
    }
    kinds
}

/// Walks one page for the instances of `master`, adding them to `walk`.
fn walk_page(page: &Page, master: &Master, caps: &UpdateCaps, walk: &mut Walk) -> Result<(), Problem> {
    let mut stack: Vec<(&ShapeList, usize)> = vec![(&page.shapes, 0)];
    // The depth of the frame holding the members of the instance the walk is inside, if it is inside one.
    let mut inside: Option<usize> = None;
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        if inside.is_some_and(|depth| stack.len() < depth) {
            inside = None;
        }
        walk.read = walk.read.saturating_add(1);
        if walk.read > MAX_SCANNED_SHAPES {
            return Err(Problem::failed("The drawing is too large to look for the instances of the master: nothing was changed."));
        }
        if !shape.del && shape.master == Some(master.id) {
            if inside.is_some() {
                return Err(Problem::failed(NESTED));
            }
            if walk.found.len() >= caps.instances {
                return Err(too_many(master));
            }
            let mut path: Vec<u32> =
                stack[..stack.len().saturating_sub(1)].iter().map(|(_, next)| u32::try_from(next.saturating_sub(1)).unwrap_or(u32::MAX)).collect();
            path.push(u32::try_from(at).unwrap_or(u32::MAX));
            walk.found.push(Located { page: page.id, path });
            inside = Some(stack.len().saturating_add(1));
        }
        if stack.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    Ok(())
}

/// Every instance of the master `master` on the pages of `doc`, in the order of the document, found by a walk that reads no more than [`MAX_SCANNED_SHAPES`] shapes. An update past `caps`
/// is refused in words.
pub(super) fn find(doc: &Document, master: &Master, caps: &UpdateCaps) -> Result<Vec<Located>, Problem> {
    let mut walk = Walk::default();
    for page in doc.pages.iter() {
        walk_page(page, master, caps, &mut walk)?;
    }
    Ok(walk.found)
}

/// Whether the members `old` already are the members `new` would make: each live shape of `new`, in order and at every depth, has a member that stands for it, and none of them has to change its
/// kind. Members that stand for nothing are not compared.
fn unchanged(old: &ShapeList, new: &ShapeList, kinds: &HashMap<u32, ShapeType>) -> bool {
    let mut work: Vec<(&ShapeList, &ShapeList, usize)> = vec![(old, new, 1)];
    while let Some((old, new, depth)) = work.pop() {
        let mut standing = old.iter().filter(|m| stands_for(m).is_some());
        let mut live = new.iter().filter(|s| !s.del);
        loop {
            match (standing.next(), live.next()) {
                (None, None) => break,
                (Some(member), Some(shape)) => {
                    if member.master_shape != Some(shape.id) || (kinds.get(&shape.id) == Some(&member.kind) && member.kind != shape.kind) {
                        return false;
                    }
                    if depth < MAX_SHAPE_DEPTH && !(member.children.is_empty() && shape.children.is_empty()) {
                        work.push((&member.children, &shape.children, depth + 1));
                    }
                }
                _ => return false,
            }
        }
    }
    true
}

/// The members `old` become when they follow `source`, or `None` when they already do. New members are given the `ID`s from `next` on.
fn rebuild(old: &ShapeList, source: &ShapeList, kinds: &HashMap<u32, ShapeType>, next: &mut u32) -> Result<Option<Rebuilt>, Problem> {
    if unchanged(old, source, kinds) {
        return Ok(None);
    }
    let mut build = Build { by_id: HashMap::new(), kinds, next: *next, added: 0 };
    build.collect(old);
    let mut members = build.list(source, 1)?;
    members.extend(old.iter().filter(|m| stands_for(m).is_none()).cloned());
    *next = build.next;
    let list = ShapeList::from_vec(members);
    let leaving = leaving_of(old, &ids_in(&list));
    Ok(Some(Rebuilt { list, added: build.added, removed: build.by_id.len(), leaving }))
}

/// What each instance in `found` becomes when the master `old` is given the shapes `shapes`. `ids` says, for a page, the highest `ID` the page has had and how many shapes it holds.
/// A refusal changes nothing.
pub(super) fn plan(
    doc: &Document,
    old: &Master,
    shapes: &ShapeList,
    found: Vec<Located>,
    ids: &dyn Fn(u32) -> (u32, usize),
    caps: &UpdateCaps,
) -> Result<Plan, Problem> {
    let target = Layout::of(shapes);
    let was = Layout::of(&old.shapes).kind;
    let kinds = kinds_of(&old.shapes);
    let mut starts: BTreeMap<u32, Start> = BTreeMap::new();
    let mut plan = Plan { top: target.top, ..Plan::default() };
    for at in &found {
        let shape = doc.shape(&at.at()).ok_or_else(|| Problem::failed("An instance went away while the update was worked out."))?;
        plan.touched.entry(at.page).or_default().push(shape.id);
        if let std::collections::btree_map::Entry::Vacant(slot) = starts.entry(at.page) {
            let (high, count) = ids(at.page);
            let next = high.checked_add(1).ok_or_else(|| Problem::failed("No shape ids are left on the page: nothing was changed."))?;
            slot.insert(Start { first: next, next, count });
        }
        let start = starts.get_mut(&at.page).ok_or_else(|| Problem::failed("A page went away while the update was worked out."))?;
        let kind = (shape.kind == was && target.kind != shape.kind).then(|| target.kind.clone());
        let first_id = start.next;
        let rebuilt = rebuild(&shape.children, &target.source, &kinds, &mut start.next)?;
        let (added, removed) = rebuilt.as_ref().map_or((0, 0), |r| (r.added, r.removed));
        plan.added = plan.added.saturating_add(added);
        plan.removed = plan.removed.saturating_add(removed);
        if plan.added.saturating_add(plan.removed) > caps.member_changes {
            return Err(too_many(old));
        }
        start.count = start.count.saturating_add(added).saturating_sub(removed);
        if start.count > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("A page would hold more than {MAX_SHAPES_PER_PAGE} shapes: nothing was changed.")));
        }
        if rebuilt.is_some() || kind.is_some() {
            let (first_id, leaving) = rebuilt.map_or((None, Departing::default()), |r| (Some(first_id), r.leaving));
            plan.changes.push(Change { at: at.clone(), kind, first_id, leaving });
        }
    }
    plan.highest = starts.iter().filter(|(_, s)| s.next > s.first).map(|(page, s)| (*page, s.next.saturating_sub(1))).collect();
    plan.instances = found;
    plan.source = target.source;
    plan.kinds = kinds;
    Ok(plan)
}

/// Writes what the instances change: their kind and their members. The members are made from the ones the instance holds now, which are the ones the plan read with what the update wrote
/// to them since: the plan is made again over them, and gives the same members the same `ID`s.
pub(super) fn write(doc: &mut Document, changes: Changes) -> Result<(), Problem> {
    let Changes { list, source, kinds } = changes;
    for change in list {
        let shape =
            shape_mut(doc, change.at.page, &change.at.path).ok_or_else(|| Problem::failed("An instance went away while the update was written."))?;
        if let Some(kind) = change.kind {
            shape.kind = kind;
        }
        if let Some(mut next) = change.first_id
            && let Some(made) = rebuild(&shape.children, &source, &kinds, &mut next)?
        {
            shape.edit_members(|members| *members = made.list);
        }
    }
    Ok(())
}

/// The shapes an instance is made of that stand for a shape of the master: the instance itself when it stands for one (`top`), and its members, but not a member of another scope ([`foreign`]) or
/// anything inside one.
pub(super) fn standing(doc: &Document, at: &Located, top: Option<u32>) -> Vec<Stands> {
    let here = at.at();
    let Some(instance) = doc.shape(&here) else { return Vec::new() };
    let mut out: Vec<Stands> = top.map(|stands_for| Stands { at: here.clone(), id: instance.id, stands_for }).into_iter().collect();
    let mut work: Vec<(ShapeRef, &ShapeList)> = vec![(here, &instance.children)];
    while let Some((parent, list)) = work.pop() {
        for (k, member) in list.iter().enumerate() {
            let Ok(k) = u32::try_from(k) else { break };
            if foreign(member) {
                continue;
            }
            let place = parent.child(k);
            if let Some(stands_for) = member.master_shape {
                out.push(Stands { at: place.clone(), id: member.id, stands_for });
            }
            if place.path.len() < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                work.push((place, &member.children));
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/master_window/refresh/tests.rs"]
mod tests;
