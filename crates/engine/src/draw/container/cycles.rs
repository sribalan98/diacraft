//! Membership is a tree (`docs/commands/containers.md` "Membership and what follows"): every tie a command makes is asked first
//! (`Graph::join`, `Graph::would_loop`), and a loop a file holds is broken when the file is read, in words, with nothing else changed ([`untangle`]).
//!
//! The page's shapes are walked depth first in drawing order, each following the shapes it holds by either side of their ties. A tie that leads back
//! to a shape the walk is still inside is taken out on both sides, and every other call of the shapes' `Relationships` stays in its place.
//!
//! One read of the page's ties ([`Page::read`], charged to `page::MAX_WORK` as every container read is), a step for each tie and one walk of the
//! shapes, whatever the number and length of the loops. A page past the budget is left as it was, and the note says it was not looked at.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE};

use super::page::Page;
use super::release::{Hit, write_back};
use crate::draw::Problem;
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, MEMBERS, ON_EDGE, Ties};

/// The ties a note names one by one; it counts the rest.
const NAMED: usize = 5;

/// A tie taken out to break a loop: the shape `member` is no longer a member of `container` (the same shape for a tie of a shape to itself).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Broken {
    pub container: u32,
    pub member: u32,
}

/// The shapes a page's ties hold, by their place in its list: what each holds by either side of the ties (it lists them under 1, or they name it under 4 or an edge), and the ties
/// themselves of the shapes that have a list of them.
struct Held {
    /// The ties of each shape that has a list of them, by its place.
    own: BTreeMap<usize, Ties>,
    /// For each place, the places of the shapes it holds, each once, in drawing order.
    holds: HashMap<usize, Vec<usize>>,
    /// The places of the shapes that tie themselves to themselves.
    selfish: Vec<usize>,
}

/// The masters that have a shape with a `Relationships` cell of its own, which their instances take: a look at each shape of each master, at most [`MAX_SHAPES_PER_PAGE`] in all.
fn masters_with_ties(doc: &Document) -> HashSet<u32> {
    let mut out = HashSet::new();
    let mut visits = MAX_SHAPES_PER_PAGE;
    for master in doc.masters.iter() {
        let mut stack: Vec<&diacraft_doc::Shape> = master.shapes.iter().map(|s| &**s).collect();
        while let Some(shape) = stack.pop() {
            if visits == 0 {
                // Past the most that is looked at, every master is taken to have one: its instances' pages are read.
                return doc.masters.iter().map(|m| m.id).collect();
            }
            visits -= 1;
            if shape.sheet.cell("Relationships").is_some() {
                out.insert(master.id);
                break;
            }
            stack.extend(shape.children.iter().map(|c| &**c));
        }
    }
    out
}

/// Whether a page has a shape whose `Relationships` could tie it to another: one of its own, or its master's. A page with none is not read.
fn may_hold_ties(page: &diacraft_doc::Page, masters: &HashSet<u32>) -> bool {
    page.shapes.iter().any(|s| s.sheet.cell("Relationships").is_some() || s.master.is_some_and(|m| masters.contains(&m)))
}

/// Breaks every loop of containers on every page of `doc`, as a file is read. → the notes, in words: one for each page that had a loop, and one for a page that was
/// past the budget and was not looked at. A document with no tie costs a look at each shape's cells.
pub(crate) fn untangle(doc: &mut Document) -> Vec<String> {
    let masters = masters_with_ties(doc);
    let pages: Vec<u32> = doc.pages.iter().filter(|p| may_hold_ties(p, &masters)).map(|p| p.id).collect();
    let mut notes = Vec::new();
    for page in pages {
        match untangle_page(doc, page, None) {
            Ok(broken) if broken.is_empty() => {}
            Ok(broken) => notes.push(loop_words(page, &broken)),
            Err(problem) => notes.push(format!("the containers of page {page} were not looked at for a loop: {}", problem.message)),
        }
    }
    notes
}

/// The words of the ties taken out of the loops of page `page`.
pub(crate) fn loop_words(page: u32, broken: &[Broken]) -> String {
    let n = broken.len();
    let mut named: Vec<String> = broken
        .iter()
        .take(NAMED)
        .map(|b| {
            if b.container == b.member {
                format!("shape {} no longer names itself as its own member or container", b.member)
            } else {
                format!("shape {} is no longer a member of container {}", b.member, b.container)
            }
        })
        .collect();
    if n > NAMED {
        named.push(format!("and {} more", n - NAMED));
    }
    format!(
        "the containers of page {page} made a loop, a container held through the shapes it holds: {n} tie{} that closed it {} taken out, and nothing else was changed ({})",
        if n == 1 { "" } else { "s" },
        if n == 1 { "was" } else { "were" },
        named.join("; ")
    )
}

/// Reads the ties of the page's own shapes (only those of `only`, when given) and what each holds by them. A step of the page's budget for each tie.
fn read_ties(doc: &Document, p: &Page<'_>, page: u32, only: Option<&HashSet<u32>>) -> Result<Held, Problem> {
    let mut own: BTreeMap<usize, Ties> = BTreeMap::new();
    let mut ids: HashMap<usize, u32> = HashMap::new();
    let Some(list) = doc.page(page) else { return Ok(Held { own, holds: HashMap::new(), selfish: Vec::new() }) };
    for (at, shape) in list.shapes.iter().enumerate() {
        p.work.charge(1)?;
        if p.at(shape.id) != Some(at) || only.is_some_and(|o| !o.contains(&shape.id)) {
            continue;
        }
        if shape.master.is_none() && shape.sheet.cell("Relationships").is_none() {
            continue;
        }
        if let Some(ties) = p.plain_ties(shape.id)?
            && !ties.calls.is_empty()
        {
            own.insert(at, ties);
            ids.insert(at, shape.id);
        }
    }
    let place = |id: u32| p.at(id).filter(|_| only.is_none_or(|o| o.contains(&id)));
    let mut holds: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut selfish: Vec<usize> = Vec::new();
    for (at, ties) in &own {
        let me = ids.get(at).copied().unwrap_or(u32::MAX);
        let mut own_self = false;
        // A list holds its members too: a lane that holds its own list is a loop as a container that holds itself is.
        for m in ties.ids(MEMBERS).into_iter().chain(ties.ids(LIST_MEMBERS)) {
            p.work.charge(1)?;
            if m == me {
                own_self = true;
            } else if let Some(k) = place(m) {
                holds.entry(*at).or_default().push(k);
            }
        }
        for code in std::iter::once(IN_CONTAINER).chain(ON_EDGE).chain([IN_LIST]) {
            for c in ties.ids(code) {
                p.work.charge(1)?;
                if c == me {
                    own_self = true;
                } else if let Some(k) = place(c) {
                    holds.entry(k).or_default().push(*at);
                }
            }
        }
        if own_self {
            selfish.push(*at);
        }
    }
    for list in holds.values_mut() {
        list.sort_unstable();
        list.dedup();
    }
    Ok(Held { own, holds, selfish })
}

/// The ties that close a loop, as (the place of the shape that holds, the place of the one it holds): one walk, depth first, from each shape in drawing order, and a step for each tie
/// followed.
fn closing(p: &Page<'_>, read: &Held) -> Result<Vec<(usize, usize)>, Problem> {
    // 1 on the way down, 2 done.
    let mut state: HashMap<usize, u8> = HashMap::with_capacity(read.holds.len());
    let mut out: Vec<(usize, usize)> = Vec::new();
    let empty: Vec<usize> = Vec::new();
    let mut roots: Vec<usize> = read.holds.keys().copied().collect();
    roots.sort_unstable();
    for root in roots {
        if state.contains_key(&root) {
            continue;
        }
        state.insert(root, 1);
        let mut frames: Vec<(usize, usize)> = vec![(root, 0)];
        while let Some(frame) = frames.last_mut() {
            let (at, next) = *frame;
            let children = read.holds.get(&at).unwrap_or(&empty);
            let Some(child) = children.get(next).copied() else {
                state.insert(at, 2);
                frames.pop();
                continue;
            };
            frame.1 = next + 1;
            p.work.charge(1)?;
            match state.get(&child) {
                None => {
                    state.insert(child, 1);
                    frames.push((child, 0));
                }
                Some(1) => out.push((at, child)),
                Some(_) => {}
            }
        }
    }
    Ok(out)
}

/// Breaks the loops of containers on page `page`, among the shapes `only` when given (the copies a paste made): the tie that closes each is taken out on both sides and the shapes'
/// `Relationships` are written again, every other call in its place. → the ties taken out, in the order the walk met them.
pub(crate) fn untangle_page(doc: &mut Document, page: u32, only: Option<&HashSet<u32>>) -> Result<Vec<Broken>, Problem> {
    let (hits, broken) = {
        let p = Page::read(doc, page)?;
        let mut read = read_ties(doc, &p, page, only)?;
        let loops = closing(&p, &read)?;
        if loops.is_empty() && read.selfish.is_empty() {
            return Ok(Vec::new());
        }
        let id_at = |at: usize| doc.page(page).and_then(|l| l.shapes.get(at)).map_or(0, |s| s.id);
        let mut changed: HashSet<usize> = HashSet::new();
        let mut broken: Vec<Broken> = Vec::new();
        for at in std::mem::take(&mut read.selfish) {
            let me = id_at(at);
            if let Some(ties) = read.own.get_mut(&at) {
                ties.remove(MEMBERS, me);
                ties.remove(LIST_MEMBERS, me);
                for code in std::iter::once(IN_CONTAINER).chain(ON_EDGE).chain([IN_LIST]) {
                    ties.remove(code, me);
                }
                changed.insert(at);
                broken.push(Broken { container: me, member: me });
            }
        }
        for (holder, held) in loops {
            let (container, member) = (id_at(holder), id_at(held));
            // The tie is on either side or both: the container's list of members, and the member's name for its container.
            if let Some(ties) = read.own.get_mut(&holder) {
                let (a, b) = (ties.remove(MEMBERS, member), ties.remove(LIST_MEMBERS, member));
                if a || b {
                    changed.insert(holder);
                }
            }
            if let Some(ties) = read.own.get_mut(&held) {
                let mut any = false;
                for code in std::iter::once(IN_CONTAINER).chain(ON_EDGE).chain([IN_LIST]) {
                    any |= ties.remove(code, container);
                }
                if any {
                    changed.insert(held);
                }
            }
            broken.push(Broken { container, member });
        }
        let hits: Vec<Hit> =
            read.own.into_iter().filter(|(at, _)| changed.contains(at)).map(|(at, ties)| Hit::of_page(at, ties)).collect::<Result<_, _>>()?;
        (hits, broken)
    };
    write_back(doc, page, hits)?;
    Ok(broken)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/container/cycles/tests.rs"]
mod tests;
