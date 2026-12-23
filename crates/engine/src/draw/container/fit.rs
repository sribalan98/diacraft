//! A container's size: the box that holds its members, Fit to Contents, the automatic resizing and the shapes on its edges (`docs/commands/containers.md`).
//! A design's box is made deep enough that its heading's share holds
//! the strip.
//!
//! Not resized: a container with no member, a turned or flipped one and a group that is no design's (the command says so), one that holds itself
//! through a loop, and one on a locked layer, which is noted and round which the ones above it are fitted as it is.
//!
//! One plan, one write: the containers a fit reaches (those named and every one above them) are ordered each after the ones it holds and planned in
//! memory from their members' boxes, then sized in one write (`draw::shapes::resize_cells`), and the page is recalculated once. A plan past
//! [`MAX_FITTED`] containers is refused in words before anything is written; the work is the edit's one budget (`page::Work`).

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, SheetRef};

use super::lists;
use super::page::{Page, Rect, Unique, Work};
use super::settings::{Resize, Settings};
use crate::draw::move_lock::MoveLock;
use crate::draw::shapes::{move_each, resize_cells};
use crate::draw::ties::ON_EDGE;
use crate::draw::{Problem, protect, settle};
use crate::stencil::container::{Side, StyleSpec, find_style};

/// The most containers one command fits (the ones it is asked to fit and every one above them). A hundred levels of nesting is a drawing; thousands of containers that hold the same
/// shapes are not, and the plan is refused before anything is written.
pub const MAX_FITTED: usize = 4_096;

/// How near the edge a shape has to lie on an axis a move lock holds to be attached there, in inches on paper. In the reference application one 0.05 inch off is attached and one 0.75 inch off is not;
/// the number between is ours.
const AT_EDGE_INCHES: f64 = 0.1;

/// The smallest a container is made, in drawing units: a box of no width or height is not a box.
const LEAST: f64 = 1.0e-3;

/// What a fit did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fitted {
    /// The containers whose size changed.
    pub resized: Vec<u32>,
    /// The containers that were not resized because they are turned or flipped, a group, or hold themselves.
    pub skipped: Vec<u32>,
    /// The shapes moved to stay on the edge of a container that was resized.
    pub moved: Vec<u32>,
    /// The containers on a locked layer that were left as they were: not resized, and no member joined or left them. What the command's
    /// answer notes ([`super::locked_notes`]).
    pub locked: Vec<u32>,
}

/// What one container becomes: its new box and the shapes to move to keep the ones on its edges there.
struct Plan {
    id: u32,
    to: Rect,
    moves: Moves,
    /// Where the container is in the page's list and its style, for the outline to be made again for the new size, when it is one of the gallery's.
    outline: Option<(usize, &'static StyleSpec, Side, f64)>,
}

/// Shapes to move and the distance each goes by, in drawing units.
pub(super) type Moves = Vec<(u32, (f64, f64))>;

impl Fitted {
    /// Adds the containers `more` to those passed over, each once.
    pub(crate) fn passed(mut self, more: Vec<u32>) -> Fitted {
        let mut seen: HashSet<u32> = self.locked.iter().copied().collect();
        for id in more {
            if seen.insert(id) {
                self.locked.push(id);
            }
        }
        self
    }
}

/// The box of what a container holds with the margin round it, `None` when it holds none that has a box. `planned` holds the boxes already planned for containers among the members. The
/// container's own box is this grown by its heading ([`Settings::fit_box`]).
pub(super) fn needed(page: &Page<'_>, id: u32, settings: &Settings, planned: &HashMap<u32, Rect>) -> Result<Option<Rect>, Problem> {
    let mut all: Option<Rect> = None;
    for m in page.members_of(id)? {
        // A member that sits on an edge is on the border: it follows the container's size and does not ask for any (or each fit would grow the box to hold it, and move it out).
        if page.attached(m, id)? {
            continue;
        }
        let b = match planned.get(&m) {
            Some(b) => Some(*b),
            None => page.bounds(m)?,
        };
        if let Some(b) = b {
            all = Some(all.map_or(b, |a| a.union(b)));
        }
    }
    let Some(r) = all else { return Ok(None) };
    let m = settings.margin;
    Ok(Some(Rect { x0: r.x0 - m, y0: r.y0 - m, x1: r.x1 + m, y1: r.y1 + m }))
}

/// The containers a fit reaches, each after the containers it holds: `ids` and every container above them, in the order a plan can take them (a container's members that are
/// among them come first). A container that is in a cycle is returned in `cyclic`. Refused in words past [`MAX_FITTED`].
fn reach(page: &Page<'_>, ids: &[u32]) -> Result<(Vec<u32>, HashSet<u32>), Problem> {
    let too_many = || {
        Problem::failed(format!(
            "one command fits at most {MAX_FITTED} containers, and this one reaches more (every container above the ones named is fitted too): fit fewer, or take shapes out of some of the containers"
        ))
    };
    let mut group = Unique::new();
    let mut stack: Vec<u32> = Vec::new();
    for id in ids {
        if page.has(*id) && page.is_container(*id) && group.push(*id) {
            stack.push(*id);
        }
    }
    while let Some(c) = stack.pop() {
        for above in page.containers_of(c)? {
            if page.is_container(above) && group.push(above) {
                if group.len() > MAX_FITTED {
                    return Err(too_many());
                }
                stack.push(above);
            }
        }
        if group.len() > MAX_FITTED {
            return Err(too_many());
        }
    }
    let all: Vec<u32> = group.into_vec();
    let in_group: HashSet<u32> = all.iter().copied().collect();
    // Depth first, a container after the members of it that are in the group; 0 not seen, 1 on the way down, 2 done.
    let mut state: HashMap<u32, u8> = HashMap::with_capacity(all.len());
    let mut order: Vec<u32> = Vec::with_capacity(all.len());
    let mut cyclic: HashSet<u32> = HashSet::new();
    for start in &all {
        if state.contains_key(start) {
            continue;
        }
        let mut frames: Vec<(u32, Vec<u32>, usize)> = Vec::new();
        state.insert(*start, 1);
        frames.push((*start, page.members_of(*start)?.into_iter().filter(|m| in_group.contains(m)).collect(), 0));
        while let Some(frame) = frames.last_mut() {
            let (c, children, at) = (frame.0, &frame.1, frame.2);
            if let Some(child) = children.get(at).copied() {
                frame.2 += 1;
                match state.get(&child).copied() {
                    None => {
                        state.insert(child, 1);
                        let below: Vec<u32> = page.members_of(child)?.into_iter().filter(|m| in_group.contains(m)).collect();
                        frames.push((child, below, 0));
                    }
                    Some(1) => {
                        cyclic.insert(child);
                        cyclic.insert(c);
                    }
                    Some(_) => {}
                }
            } else {
                state.insert(c, 2);
                order.push(c);
                frames.pop();
            }
        }
    }
    Ok((order, cyclic))
}

/// Plans the new box of a container: `forced` fits it whatever its setting says (the Fit to Contents command).
fn plan_one(page: &Page<'_>, id: u32, forced: bool, planned: &HashMap<u32, Rect>, skipped: &mut Vec<u32>) -> Result<Option<Plan>, Problem> {
    let settings = Settings::read(page, id)?;
    let mode = if forced { Resize::Fit } else { settings.resize };
    if mode == Resize::None || !page.usable(id)? {
        return Ok(None);
    }
    // **A frame of a file keeps the room it had round its lists**: a frame that holds no margin of its own has none for Expand as Needed to add, so a lane that
    // goes does not grow it by the default margin before the structure is laid out (the layout takes the room it finds round the lists). The Fit to Contents command and a frame set to Always
    // Fit keep the margin the Margins menu marks, and a frame that holds `User.visMargins` keeps it.
    let settings = if mode == Resize::Expand && !settings.margin_held && lists::is_file_frame(page, id)? {
        Settings { margin: 0.0, ..settings }
    } else {
        settings
    };
    let Some(sheet) = page.sheet(id) else { return Ok(None) };
    // A group is left as it is, but for a design, whose members follow its box by their formulas.
    let is_group = settings.design.is_none() && page.shape_ref(id).and_then(|r| page.doc.shape(&r)).is_some_and(|s| !s.children.is_empty());
    if page.reader.pose(&sheet).is_turned_or_flipped() || is_group {
        skipped.push(id);
        return Ok(None);
    }
    let (Some(now), Some(content)) = (page.bounds(id)?, needed(page, id, &settings, planned)?) else { return Ok(None) };
    let to = match mode {
        Resize::Fit => settings.fit_box(content, None),
        _ => {
            let grown = settings.fit_box(content, Some(now));
            if now.holds(&grown) {
                return Ok(None);
            }
            grown
        }
    };
    if now.holds(&to) && to.holds(&now) {
        return Ok(None);
    }
    // A container on a locked layer is not resized: passed over, and noted.
    if page.on_locked_layer(id)? {
        page.pass_over(id);
        return Ok(None);
    }
    let to = Rect { x1: to.x1.max(to.x0 + LEAST), y1: to.y1.max(to.y0 + LEAST), ..to };
    let moves = edge_moves(page, id, &to)?;
    let outline = settings.style.as_deref().and_then(find_style).zip(page.at(id)).map(|(style, at)| (at, style, settings.heading, settings.band));
    Ok(Some(Plan { id, to, moves, outline }))
}

/// The moves that put the shapes on the edges of container `id` back on them when the container is the box `to`: each pin goes to the edge it is on.
pub(super) fn edge_moves(page: &Page<'_>, id: u32, to: &Rect) -> Result<Moves, Problem> {
    let mut moves = Vec::new();
    for member in page.members_of(id)? {
        let ties = page.ties(member)?;
        let Some(edge) = ON_EDGE.iter().position(|code| ties.contains(*code, id)) else { continue };
        let Some(b) = page.bounds(member)? else { continue };
        let by = onto_edge(&b, edge, to);
        if by != (0.0, 0.0) {
            moves.push((member, by));
        }
    }
    Ok(moves)
}

/// The distance that takes the middle of the box `b` to the edge `edge` of the box `to` (0 to 3: left, right, top, bottom). Along the edge it keeps its place, within the box.
fn onto_edge(b: &Rect, edge: usize, to: &Rect) -> (f64, f64) {
    let (cx, cy) = b.centre();
    let along = (cx.clamp(to.x0, to.x1) - cx, cy.clamp(to.y0, to.y1) - cy);
    match edge {
        0 => (to.x0 - cx, along.1),
        1 => (to.x1 - cx, along.1),
        2 => (along.0, to.y1 - cy),
        _ => (along.0, to.y0 - cy),
    }
}

/// How the shape `id` moves when a person attaches it to the edge `edge` of the container `container`. **A move lock holds the shape on its axis**: a shape at the edge on that axis,
/// within [`AT_EDGE_INCHES`], is attached and keeps its place there, and one farther off is refused in words that name the lock, as it cannot be put on the edge.
pub(super) fn attach_move(page: &Page<'_>, id: u32, container: u32, edge: usize) -> Result<(f64, f64), Problem> {
    let to = page.bounds(container)?.ok_or_else(|| Problem::failed("the container has no box"))?;
    let (Some(b), Some(at)) = (page.bounds(id)?, page.shape_ref(id)) else { return Ok((0.0, 0.0)) };
    let (dx, dy) = onto_edge(&b, edge, &to);
    let lock = MoveLock::of(&page.reader, &SheetRef::Shape(at.clone()));
    let off = |by: f64| by.abs() > AT_EDGE_INCHES * page.k;
    let (cell, way, across) = if lock.x && off(dx) {
        ("LockMoveX", "left and right", edge < 2)
    } else if lock.y && off(dy) {
        ("LockMoveY", "up and down", edge >= 2)
    } else {
        return Ok((dx, dy));
    };
    let side = ["left", "right", "top", "bottom"].get(edge).copied().unwrap_or("bottom");
    let place = if across { format!("away from the {side} edge") } else { format!("past the end of the {side} edge") };
    let name = protect::name_of(page.doc, &at, id);
    Err(Problem::failed(format!(
        "{name} is locked against moving {way} (`{cell}`) and lies {place} of container {container}, so it was not attached{}",
        protect::CLEAR_LOCK
    )))
}

/// Fits the containers `ids` and, in turn, the containers above each one that changes size: planned in one pass, written in one. `forced` is the Fit to Contents
/// command; without it each container follows its own Automatic Resize setting.
pub(super) fn refit(doc: &mut Document, page: u32, ids: &[u32], forced: bool) -> Result<Fitted, Problem> {
    let (plans, mut skipped, locked) = {
        let p = Page::read(doc, page)?;
        let (order, cyclic) = reach(&p, ids)?;
        let named: HashSet<u32> = ids.iter().copied().collect();
        let mut planned: HashMap<u32, Rect> = HashMap::new();
        let mut plans: Vec<Plan> = Vec::new();
        let mut skipped: Vec<u32> = Vec::new();
        for id in order {
            if cyclic.contains(&id) {
                skipped.push(id);
                continue;
            }
            if let Some(plan) = plan_one(&p, id, forced && named.contains(&id), &planned, &mut skipped)? {
                planned.insert(id, plan.to);
                plans.push(plan);
            }
        }
        (plans, skipped, p.passed_over())
    };
    skipped.sort_unstable();
    skipped.dedup();
    let mut out = Fitted { skipped, locked, ..Fitted::default() };
    if plans.is_empty() {
        return Ok(out);
    }
    // Every container is sized in one write and the page is recalculated once; each is charged in proportion to the page (the recalculation compares it with what it was).
    let work = Work::new();
    let size = doc.page(page).map_or(0, |p| p.shapes.len());
    work.charge(size / 16 + 1)?;
    let before = doc.clone();
    for plan in &plans {
        work.charge(16 + size / 64)?;
        resize_cells(doc, page, plan.id, plan.to.x0, plan.to.y0, plan.to.width(), plan.to.height())?;
        if let Some((at, style, side, band)) = plan.outline {
            super::regeometry(doc, page, at, style, side, (plan.to.width(), plan.to.height()), band)?;
        }
        out.resized.push(plan.id);
    }
    settle(doc, &before, page, &out.resized, &[])?;
    let moves: Vec<(u32, (f64, f64))> = plans.iter().flat_map(|p| p.moves.iter().copied()).collect();
    if !moves.is_empty() {
        work.charge(16 + size / 64)?;
        move_each(doc, page, &moves)?;
        out.moved = moves.iter().map(|(id, _)| *id).collect();
    }
    // A lane that was fitted makes the lanes after it make room.
    super::lists::after_resize(doc, page, &out.resized)?;
    Ok(out)
}
