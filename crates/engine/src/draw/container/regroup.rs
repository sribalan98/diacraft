//! What Group, Ungroup, Add to Group and Remove from Group do to the containers and lists round the shapes they take (`docs/commands/containers.md`; the commands are in `draw/group.rs` and `draw/group/members.rs`).
//!
//! * **A container takes what it holds along**, at every depth ([`with_held`]). The ties between two shapes of one group stay, written on both sides, and rest while the shapes are in the
//!   group ([`part`] takes out the ties across its frame).
//! * **A group takes the place of its shapes** in the containers that named them, and its members take the group's place when it is taken apart ([`Regroup`]).
//! * **A locked container loses no member** and neither does one on a locked layer: the command is refused before it writes anything.
//!
//! A page with no container costs a question to the session's index of it (`page_index.rs`).

use std::collections::{BTreeMap, HashSet};

use diacraft_doc::{Document, ShapeRef, ShapeType};
use diacraft_sort::SharedSort as _;

use super::membership::Graph;
use super::page::{Page, Unique};
use super::release::{Hit, write_back};
use super::settings::Settings;
use super::{fit_after, frozen_words, holding, items, lock_shuts_out, locked_holder, locked_words};
use crate::draw::Problem;
use crate::draw::arrange::siblings;
use crate::draw::ties::{CALLOUTS, IN_CONTAINER, IN_LIST, LIST_MEMBERS, MEMBERS, ON_EDGE, TARGET, Ties};

/// The place of new members in a container of a list.
struct Seat {
    container: u32,
    /// The members of the container in their new order, the shapes in `joining` among them.
    order: Vec<u32>,
    /// The shapes that join it, or are in it already.
    joining: Vec<u32>,
}

/// What a command that regroups shapes does to the containers round them: worked out before it writes anything, and written once the lists are made again.
#[derive(Default)]
pub(in crate::draw) struct Regroup {
    /// The seats in the containers of each list, by the path of the shape the list was in.
    seats: BTreeMap<Vec<u32>, Vec<Seat>>,
    /// The containers and lists of the page that lose shapes and take no group for them: they are brought to their setting after.
    lost: Vec<u32>,
}

/// A group that shapes leave.
pub(in crate::draw) struct Left<'a> {
    pub(in crate::draw) id: u32,
    pub(in crate::draw) at: &'a ShapeRef,
    /// The members that leave it, in drawing order.
    pub(in crate::draw) leaving: Vec<u32>,
    /// Whether the group goes with them.
    pub(in crate::draw) goes: bool,
}

impl Regroup {
    /// For the group `group` made of `shapes`, which are all in the list inside the shape at `parent`: it takes their place in the containers that held them.
    pub(in crate::draw) fn grouped(doc: &Document, page: u32, parent: &[u32], shapes: &[(u32, ShapeRef)], group: u32) -> Result<Regroup, Problem> {
        let Some(p) = read(doc, page, parent)? else { return Ok(Regroup::default()) };
        let ids: Vec<u32> = shapes.iter().map(|(id, _)| *id).collect();
        let set: HashSet<u32> = ids.iter().copied().collect();
        refuse_taken(&p, &ids, &set, "grouped")?;
        let mut seats = Vec::new();
        for container in homes(&p, &set, &ids)? {
            let order = replaced(&p.members_of(container)?, &set, &[group]);
            seats.push(Seat { container, order, joining: vec![group] });
        }
        let lost = lost_by(doc, page, parent, &ids, |c| seats.iter().any(|seat| seat.container == c))?;
        Ok(Regroup { seats: BTreeMap::from([(parent.to_vec(), seats)]), lost })
    }

    /// For `shapes` added to the group `group`, all in the list inside the shape at `parent`: they leave the containers they were in, and the group stays in its own.
    pub(in crate::draw) fn added(doc: &Document, page: u32, parent: &[u32], shapes: &[(u32, ShapeRef)], group: u32) -> Result<Regroup, Problem> {
        let Some(p) = read(doc, page, parent)? else { return Ok(Regroup::default()) };
        let ids: Vec<u32> = shapes.iter().map(|(id, _)| *id).collect();
        let set: HashSet<u32> = ids.iter().copied().collect();
        refuse_taken(&p, &ids, &set, "added to a group")?;
        let holders = p.containers_of(group)?;
        Ok(Regroup { seats: BTreeMap::new(), lost: lost_by(doc, page, parent, &ids, |c| holders.contains(&c))? })
    }

    /// For the groups `groups` that members leave, each `what` ("ungrouped", "removed from the group"): the members that no other of them holds take the place of a group that goes in the
    /// containers it was in, and stand after a group that stays. A group that goes is not taken out of a container that loses no member; members of one that stays do not join such a one.
    pub(in crate::draw) fn left(doc: &Document, page: u32, groups: &[Left<'_>], what: &str) -> Result<Regroup, Problem> {
        let mut by_list: BTreeMap<Vec<u32>, Vec<&Left<'_>>> = BTreeMap::new();
        for group in groups {
            // A locked container in the group loses no member either.
            if !group.goes
                && let Some(inner) = read(doc, page, &group.at.path)?
            {
                refuse_loss(&inner, &group.leaving, &group.leaving.iter().copied().collect(), what)?;
            }
            by_list.entry(list_of(group.at)).or_default().push(group);
        }
        let mut seats: BTreeMap<Vec<u32>, Vec<Seat>> = BTreeMap::new();
        for (parent, groups) in by_list {
            let Some(p) = read(doc, page, &parent)? else { continue };
            let mut here: BTreeMap<u32, Seat> = BTreeMap::new();
            for group in groups {
                let holders = p.containers_of(group.id)?;
                if holders.is_empty() {
                    continue;
                }
                if group.goes {
                    refuse_taken(&p, &[group.id], &HashSet::from([group.id]), what)?;
                }
                let members = roots_among(doc, page, group)?;
                let new: Vec<u32> = (!group.goes).then_some(group.id).into_iter().chain(members.iter().copied()).collect();
                for container in holders {
                    if !p.usable(container)? || p.on_locked_layer(container)? || lock_shuts_out(&p, container, group.id)? {
                        continue;
                    }
                    let seat = match here.entry(container) {
                        std::collections::btree_map::Entry::Occupied(seat) => seat.into_mut(),
                        std::collections::btree_map::Entry::Vacant(slot) => {
                            slot.insert(Seat { container, order: p.members_of(container)?, joining: Vec::new() })
                        }
                    };
                    seat.order = replaced(&seat.order, &HashSet::from([group.id]), &new);
                    seat.joining.extend(members.iter().copied());
                }
            }
            seats.insert(parent, here.into_values().collect());
        }
        Ok(Regroup { seats, lost: Vec::new() })
    }

    /// Writes the seats, once the shapes stand in their new lists and the ties to what is gone are out. `now` gives the path of the shape a list is in from the one it was in.
    pub(in crate::draw) fn seat(&self, doc: &mut Document, page: u32, now: impl Fn(&[u32]) -> Vec<u32>) -> Result<(), Problem> {
        for (was, seats) in &self.seats {
            if seats.is_empty() {
                continue;
            }
            let graph = {
                let p = Page::read_in(doc, page, &now(was))?;
                let mut graph = Graph::new();
                // A container that left the list with the shapes takes none of the others.
                for Seat { container, order, joining } in seats.iter().filter(|seat| p.has(seat.container)) {
                    for member in joining {
                        // A formula that is no list of ties is left as it is, and a tie that would close a loop is not made.
                        if p.has(*member) && p.usable(*member)? && !graph.would_loop(&p, *container, *member)? {
                            graph.join(&p, *container, *member, None)?;
                        }
                    }
                    graph.member_order(&p, *container, order)?;
                }
                graph
            };
            graph.write(doc, page)?;
        }
        Ok(())
    }

    /// Brings the containers and lists that lost shapes to their setting, as a delete does.
    pub(in crate::draw) fn fit(&self, doc: &mut Document, page: u32) -> Result<(), Problem> {
        fit_after(doc, page, &self.lost).map(|_| ())
    }
}

/// The path of the list a shape at `at` is in: empty for the page's.
fn list_of(at: &ShapeRef) -> Vec<u32> {
    at.path.split_last().map(|(_, up)| up.to_vec()).unwrap_or_default()
}

/// Reads the list inside the shape at `parent` (the page's own when it is empty): `None` when it holds no container.
fn read<'a>(doc: &'a Document, page: u32, parent: &[u32]) -> Result<Option<Page<'a>>, Problem> {
    if parent.is_empty() && !crate::draw::page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(None);
    }
    Ok(Some(Page::read_in(doc, page, parent)?).filter(|p| !p.containers.is_empty()))
}

/// The shapes `shapes` (in document order) and what the containers and lists among them hold, at every depth, each from its own list, in document order. A shape that comes along and is on a
/// locked layer is refused in the words: it cannot be `what`.
pub(in crate::draw) fn with_held(doc: &Document, page: u32, shapes: Vec<(u32, ShapeRef)>, what: &str) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let mut by_list: BTreeMap<Vec<u32>, Vec<u32>> = BTreeMap::new();
    for (id, at) in &shapes {
        by_list.entry(list_of(at)).or_default().push(*id);
    }
    let mut along: Vec<(u32, ShapeRef)> = Vec::new();
    for (parent, ids) in &by_list {
        let Some(p) = read(doc, page, parent)? else { continue };
        along.extend(p.contents(ids)?.into_iter().filter_map(|id| p.shape_ref(id).map(|at| (id, at))));
    }
    if along.is_empty() {
        return Ok(shapes);
    }
    let followers = along.iter().filter_map(|(id, at)| doc.shape(at).map(|shape| (*id, at.clone(), &**shape)));
    crate::draw::layers::refuse_locked_followers(doc, page, followers, what)?;
    let mut all = shapes;
    all.extend(along);
    all.shared_sort_by(|a, b| a.1.path.cmp(&b.1.path));
    all.dedup_by(|a, b| a.1.path == b.1.path);
    Ok(all)
}

/// Refuses in words what would take one of `ids` out of a container or a classifier under Lock Container that is not in `going` itself, so that the shape is `what`.
pub(super) fn refuse_loss(p: &Page<'_>, ids: &[u32], going: &HashSet<u32>, what: &str) -> Result<(), Problem> {
    for id in ids {
        if let Some(c) = locked_holder(p, *id, going)? {
            return Err(locked_words(*id, c, what));
        }
        // An item of a classifier under Lock Container is not taken alone: the list loses no item.
        if let Some(list) = p.list_of(*id)?.filter(|list| !going.contains(list))
            && Settings::read(p, list)?.locked
            && items::is_classifier(p, list)?
            && p.list_members_of(list)?.contains(id)
        {
            return Err(locked_words(*id, list, what));
        }
    }
    Ok(())
}

/// [`refuse_loss`] for a command that takes the shapes `shapes`, all of one list, off it (a shape operation deletes its originals).
pub(in crate::draw) fn refuse_lost(doc: &Document, page: u32, shapes: &[(u32, ShapeRef)], what: &str) -> Result<(), Problem> {
    let Some((_, first)) = shapes.first() else { return Ok(()) };
    let Some(p) = read(doc, page, &list_of(first))? else { return Ok(()) };
    let ids: Vec<u32> = shapes.iter().map(|(id, _)| *id).collect();
    refuse_loss(&p, &ids, &ids.iter().copied().collect(), what)
}

/// [`refuse_loss`], and the same for a container on a locked layer.
fn refuse_taken(p: &Page<'_>, ids: &[u32], going: &HashSet<u32>, what: &str) -> Result<(), Problem> {
    refuse_loss(p, ids, going, what)?;
    for id in ids {
        for c in p.containers_of(*id)?.into_iter().filter(|c| !going.contains(c)) {
            if let Some(layer) = p.locked_layer(c)? {
                return Err(frozen_words(*id, c, &layer, what));
            }
        }
    }
    Ok(())
}

/// Every container and list the shape `id` is in, at any depth: what holds it, and what holds that.
fn above(p: &Page<'_>, id: u32) -> Result<HashSet<u32>, Problem> {
    let mut seen: HashSet<u32> = HashSet::new();
    let mut stack = vec![id];
    while let Some(next) = stack.pop() {
        for holder in p.containers_of(next)?.into_iter().chain(p.list_of(next)?) {
            p.work.charge(1)?;
            if holder != id && seen.insert(holder) {
                stack.push(holder);
            }
        }
    }
    Ok(seen)
}

/// The containers a group of the shapes `set` goes in: each one that names every shape of it that no other of them holds, else the innermost that holds them all, a container that takes no member
/// (Lock Container, a locked layer) passed over; none when there is no such container.
fn homes(p: &Page<'_>, set: &HashSet<u32>, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let mut roots: Vec<u32> = Vec::new();
    for id in ids {
        if !p.containers_of(*id)?.iter().chain(&p.list_of(*id)?).any(|holder| set.contains(holder)) {
            roots.push(*id);
        }
    }
    let Some((first, rest)) = roots.split_first() else { return Ok(Vec::new()) };
    let mut named = p.containers_of(*first)?;
    let mut round = above(p, *first)?;
    for id in rest {
        let direct = p.containers_of(*id)?;
        named.retain(|c| direct.contains(c));
        let all = above(p, *id)?;
        round.retain(|c| all.contains(c));
    }
    let mut homes = Vec::with_capacity(named.len());
    for c in named {
        if !set.contains(&c) && p.usable(c)? {
            homes.push(c);
        }
    }
    if !homes.is_empty() {
        return Ok(homes);
    }
    let mut inner: Option<(usize, u32)> = None;
    for c in round {
        if set.contains(&c) || !p.takes_members(c)? || !p.usable(c)? || p.candidate(c)?.locked || p.on_locked_layer(c)? {
            continue;
        }
        // The more there is round a container, the further in it is.
        let depth = above(p, c)?.len();
        if inner.is_none_or(|(most, best)| depth > most || (depth == most && c < best)) {
            inner = Some((depth, c));
        }
    }
    Ok(inner.map(|(_, c)| vec![c]).unwrap_or_default())
}

/// `members` with the shapes in `set` taken out and `new` where the first of them was, at the end when none was there.
fn replaced(members: &[u32], set: &HashSet<u32>, new: &[u32]) -> Vec<u32> {
    let at = members.iter().position(|m| set.contains(m)).unwrap_or(members.len());
    let kept = |part: &[u32]| part.iter().copied().filter(|m| !set.contains(m)).collect::<Vec<u32>>();
    let mut out = kept(members.get(..at).unwrap_or_default());
    out.extend_from_slice(new);
    out.extend(kept(members.get(at..).unwrap_or_default()));
    out
}

/// Takes the ties between the shapes `inside` and the other shapes of the list inside the shape at `parent` out of both, one that a file wrote on one side only too: the shapes `inside` are
/// about to stand in another list, and a tie does not cross the frame of a group. A callout whose target is on the other side is tied to nothing, the end
/// of its leader where it stands. A formula that is no plain list of ties is left as it is.
pub(in crate::draw) fn part(doc: &mut Document, page: u32, parent: &[u32], inside: &HashSet<u32>) -> Result<(), Problem> {
    if parent.is_empty() && !crate::draw::page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(());
    }
    let codes: Vec<u32> = [MEMBERS, LIST_MEMBERS, IN_CONTAINER, IN_LIST, CALLOUTS, TARGET].into_iter().chain(ON_EDGE).collect();
    let mut hits: Vec<Hit> = Vec::new();
    for (at, shape) in siblings(doc, page, parent).ok_or_else(|| Problem::failed("the list of shapes went away"))?.iter().enumerate() {
        let Some(cell) = shape.sheet.cell("Relationships") else { continue };
        let mut ties = Ties::of_cell(Some(cell));
        if !ties.is_rewritable() {
            continue;
        }
        let mine = inside.contains(&shape.id);
        let targets = ties.count(TARGET);
        let mut cut = false;
        for code in &codes {
            cut |= ties.retain_sheets(*code, |id| inside.contains(&id) == mine);
        }
        if cut {
            let mut path = parent.to_vec();
            path.push(u32::try_from(at).map_err(|_| Problem::failed("too many shapes"))?);
            let freed = ties.count(TARGET) < targets;
            hits.push(Hit::new(doc, page, &path, shape, ties, freed));
        }
    }
    write_back(doc, page, hits)
}

/// The containers and lists of the page that lose the shapes `ids`, but not those that `keeps` says take a group for them. None for the list inside a group: a container there is brought to its
/// setting when it is on the page again.
fn lost_by(doc: &Document, page: u32, parent: &[u32], ids: &[u32], keeps: impl Fn(u32) -> bool) -> Result<Vec<u32>, Problem> {
    if !parent.is_empty() {
        return Ok(Vec::new());
    }
    Ok(holding(doc, page, ids)?.into_iter().filter(|c| !keeps(*c)).collect())
}

/// The members that leave the group and join a container it is in: all but the guides and those that a container among them holds. An item of a classifier is in the containers its classifier is
/// in, and an item of any other list is not.
fn roots_among(doc: &Document, page: u32, group: &Left<'_>) -> Result<Vec<u32>, Problem> {
    let p = Page::read_in(doc, page, &group.at.path)?;
    let leaving: HashSet<u32> = group.leaving.iter().copied().collect();
    let mut out = Unique::new();
    for id in &group.leaving {
        let Some(shape) = p.shape_ref(*id).and_then(|at| doc.shape(&at)).filter(|shape| shape.kind != ShapeType::Guide && !shape.del) else {
            continue;
        };
        let held = p.containers_of(shape.id)?.iter().any(|c| leaving.contains(c));
        let listed = p.list_of(shape.id)?.filter(|list| leaving.contains(list));
        let follows = match listed {
            Some(list) => !items::is_classifier(&p, list)?,
            None => false,
        };
        if !held && !follows {
            out.push(shape.id);
        }
    }
    Ok(out.into_vec())
}
