//! The phases of turning a structure over its diagonal: its parts and boxes, its moves, sides and lists, and the writes of the turned parts.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, RowKey};

use super::super::fit::Moves;
use super::super::lists::{Dir, MAX_LIST_MEMBERS, Outline, Screen, Structure, direction, is_pool, outline_of, own_role};
use super::super::page::{Page, Rect, Unique};
use super::super::settings::{number_cell, put as put_row};
use super::{by_side, heading_of, not_part, set_sides, structure_for, swapped};
use crate::draw::{Problem, require_shape_indexed};
use crate::stencil::container::Side;
use crate::stencil::swimlane::{DIRECTION_ROW, LIST_DIRECTION_ROW};

/// The structure to turn and the boxes of its parts before the turn.
pub(super) struct TurnFrame {
    s: Structure,
    lanes: Vec<u32>,
    phases: Vec<u32>,
    parts: Vec<u32>,
    boxes: Vec<(u32, Screen)>,
    barred: Option<u32>,
    whole: Screen,
}

/// What a turn does: the parts' new boxes, the shapes moved, the sides and list rows said, and the lists turned.
pub(super) struct Turn {
    parts: Vec<(u32, Rect)>,
    moves: Moves,
    sides: Vec<(u32, Side)>,
    lists: Vec<(usize, u32, Dir)>,
    said: Vec<(usize, &'static str, f64)>,
}

impl Turn {
    /// The shapes of the page the turn writes: the parts of the structure and what lies in its lanes.
    fn written(&self) -> Vec<u32> {
        self.parts.iter().map(|(id, _)| *id).chain(self.moves.iter().map(|(id, _)| *id)).collect()
    }
}

/// Reads the structure, its parts and their boxes, and refuses a structure that cannot be turned.
pub(super) fn plan_frame(p: &Page<'_>, id: u32, want: Dir) -> Result<Option<TurnFrame>, Problem> {
    let s = structure_for(p, Some(id))?;
    let dir = direction(p, s.lanes)?.ok_or_else(|| not_part(s.lanes))?;
    if dir == want {
        return Ok(None);
    }
    let lanes = p.list_members_of(s.lanes)?;
    let phases = match s.phases {
        Some(list) => p.list_members_of(list)?,
        None => Vec::new(),
    };
    if lanes.len() > MAX_LIST_MEMBERS || phases.len() > MAX_LIST_MEMBERS {
        return Err(Problem::failed(format!("a list of more than {MAX_LIST_MEMBERS} members is not turned")));
    }
    let mut parts = Unique::new();
    for id in s.frame.iter().chain(std::iter::once(&s.lanes)).chain(s.phases.iter()).chain(&lanes).chain(&phases) {
        parts.push(*id);
    }
    let parts = parts.into_vec();
    // A part another program drew has its label, and the look of its sides, in its own cells: a turn would leave them lying across it.
    for part in &parts {
        if own_role(p, *part)?.is_none() {
            return Err(Problem::bad(format!(
                "shape {part} of this cross-functional flowchart was drawn by another program, and its label and sides are drawn by its own cells, which a turn would leave across it: \
                 Orientation turns the swimlanes DiaCraft made"
            )));
        }
    }
    let mut boxes: Vec<(u32, Screen)> = Vec::with_capacity(parts.len());
    for part in &parts {
        let b =
            p.bounds(*part)?.map(Screen::of).ok_or_else(|| Problem::failed(format!("shape {part} has no box, so the structure is not turned")))?;
        if p.sheet(*part).is_some_and(|sh| p.reader.pose(&sh).is_turned_or_flipped()) {
            return Err(Problem::failed(format!("shape {part} is turned or flipped, so the structure is not turned")));
        }
        boxes.push((*part, b));
    }
    // A styled structure's bars keep their sides (the title bar stays across the top or down the left): the lists turn about their own top left corner, and the frame is their turned box
    // with the bars round it again. A pool's name strip turns with the structure.
    let barred = match s.frame {
        Some(frame) if !is_pool(p, frame)? => super::super::lists::has_strips(p, frame).map(|has| has.then_some(frame))?,
        _ => None,
    };
    if barred.is_some() {
        boxes.retain(|(part, _)| Some(*part) != s.frame);
    }
    let whole = boxes
        .iter()
        .skip(1)
        .fold(boxes.first().map(|(_, b)| *b), |a, (_, b)| a.map(|a| a.union(*b)))
        .ok_or_else(|| Problem::failed("a structure with no shape"))?;
    Ok(Some(TurnFrame { s, lanes, phases, parts, boxes, barred, whole }))
}

/// Works out the shapes to move, the sides and rows to say, and the boxes and lists of the turned parts.
pub(super) fn plan_changes(p: &Page<'_>, frame: &TurnFrame, want: Dir) -> Result<Turn, Problem> {
    let TurnFrame { s, lanes, phases, parts, boxes, barred, whole } = frame;
    let (pl, pt) = (whole.l, whole.t);
    let moves = held_moves(p, lanes, &parts.iter().copied().collect(), (pl, pt))?;
    let turned_box = |b: Screen| Screen { l: pl + (b.t - pt), t: pt + (b.l - pl), r: pl + (b.b - pt), b: pt + (b.r - pl) };
    let mut sides: Vec<(u32, Side)> = Vec::new();
    // The rows of the specification that say which way a part runs go with it, where a part holds them.
    let mut said: Vec<(usize, &'static str, f64)> = Vec::new();
    let holds = |id: u32, row: &str| p.sheet(id).is_some_and(|s| p.reader.is_set(&s, &CellAddr::in_row("User", None, RowKey::name(row), "Value")));
    for lane in lanes.iter().chain(phases) {
        let side = swapped(heading_of(p, *lane)?);
        sides.push((*lane, side));
        if let Some(at) = p.at(*lane) {
            if holds(*lane, "HeadingSide") {
                said.push((at, "HeadingSide", if side == Side::Left { 1.0 } else { 0.0 }));
            }
            if holds(*lane, "ListDirection") {
                said.push((at, "ListDirection", if side == Side::Top { 0.0 } else { 2.0 }));
            }
        }
    }
    for (list, way) in std::iter::once((s.lanes, want)).chain(s.phases.map(|list| (list, want.turned()))) {
        if let Some(at) = p.at(list)
            && holds(list, LIST_DIRECTION_ROW)
        {
            said.push((at, LIST_DIRECTION_ROW, if way == Dir::Down { 2.0 } else { 0.0 }));
        }
    }
    // A pool's name strip goes with the structure: left and top change places.
    if let Some(frame) = s.frame
        && is_pool(p, frame)?
    {
        sides.push((frame, swapped(heading_of(p, frame)?)));
    }
    let mut lists: Vec<(usize, u32, Dir)> = Vec::new();
    if let Some(at) = p.at(s.lanes) {
        lists.push((at, s.lanes, want));
    }
    if let (Some(list), Some(at)) = (s.phases, s.phases.and_then(|l| p.at(l))) {
        lists.push((at, list, want.turned()));
    }
    let mut turned_parts: Vec<(u32, Rect)> = boxes.iter().map(|(id, b)| (*id, turned_box(*b).rect())).collect();
    if let Some(frame) = *barred {
        turned_parts.push((frame, super::super::lists::with_strip(p, frame, turned_box(*whole))?.rect()));
    }
    Ok(Turn { parts: turned_parts, moves, sides, lists, said })
}

/// The moves of what the lanes hold. **What a lane holds directly** goes over the diagonal through the corner `(left, top)`: its middle goes there, and its size stays. **What a container, a list or a
/// class among it holds, at every depth, goes the distance its holder goes**, so that it lies in its holder as it did. `parts` are the structure's own shapes, which are laid out by its rules.
fn held_moves(p: &Page<'_>, lanes: &[u32], parts: &HashSet<u32>, (left, top): (f64, f64)) -> Result<Moves, Problem> {
    let mut direct = Unique::new();
    for lane in lanes {
        for held in p.parts_of(*lane)?.into_iter().filter(|held| !parts.contains(held)) {
            direct.push(held);
        }
    }
    let direct = direct.into_vec();
    let mut under: Vec<Vec<u32>> = Vec::with_capacity(direct.len());
    for holder in &direct {
        under.push(p.contents(&[*holder])?);
    }
    // A shape that a lane names and a container in the lane holds goes with that container. Containers that hold each other (a file may say so) have none above them: the first of them leads.
    let deeper: HashSet<u32> = under.iter().flatten().copied().collect();
    let (led, leaders): (Vec<_>, Vec<_>) = direct.iter().zip(&under).partition(|(id, _)| deeper.contains(*id));
    let mut placed: HashSet<u32> = parts.clone();
    let mut moves: Moves = Vec::with_capacity(direct.len().saturating_add(deeper.len()));
    for (leader, held) in leaders.into_iter().chain(led) {
        if placed.contains(leader) {
            continue;
        }
        let Some(b) = p.bounds(*leader)?.map(Screen::of) else { continue };
        let (cx, cy) = (b.l.midpoint(b.r), b.t.midpoint(b.b));
        let by = (left + (cy - top) - cx, cy - (top + (cx - left)));
        for id in std::iter::once(leader).chain(held) {
            if placed.insert(*id) {
                moves.push((*id, by));
            }
        }
    }
    Ok(moves)
}

/// Moves the shapes that lie in the lanes over the diagonal.
pub(super) fn write_moves(doc: &mut Document, page: u32, turn: &Turn) -> Result<(), Problem> {
    // The first write of a turn: none of the shapes it writes may be on a locked layer.
    crate::draw::layers::refuse_locked(doc, page, &turn.written())?;
    if !turn.moves.is_empty() {
        let mut paths = Vec::with_capacity(turn.moves.len());
        for (id, d) in &turn.moves {
            paths.push((*id, require_shape_indexed(doc, page, *id)?, *d));
        }
        crate::draw::shapes::write_moves(doc, page, &paths, &[])?;
    }
    Ok(())
}

/// Resizes the turned parts, says their sides and directions, and settles the page.
pub(super) fn write_turned(doc: &mut Document, page: u32, turn: Turn, before: &Document) -> Result<bool, Problem> {
    // The outlines are made again for the boxes the parts have turned to (and the strips go with them): the sides are put by `container.heading` after the boxes are written.
    let outlines: Vec<Option<Outline>> = {
        let p = Page::read(doc, page)?;
        let mut out = Vec::with_capacity(turn.parts.len());
        for (part, _) in &turn.parts {
            out.push(outline_of(&p, *part)?);
        }
        out
    };
    let work = super::super::page::Work::new();
    let size = doc.page(page).map_or(0, |pg| pg.shapes.len());
    for ((part, to), outline) in turn.parts.iter().zip(outlines) {
        work.charge(16 + size / 64)?;
        crate::draw::shapes::resize_cells(doc, page, *part, to.x0, to.y0, to.width(), to.height())?;
        if let Some((at, style, side, band)) = outline {
            super::super::regeometry(doc, page, at, style, side, (to.width(), to.height()), band)?;
        }
    }
    for (at, _, dir) in &turn.lists {
        put_row(doc, page, *at, DIRECTION_ROW, number_cell(dir.number()))?;
    }
    for (at, row, value) in &turn.said {
        put_row(doc, page, *at, row, number_cell(*value))?;
    }
    set_sides(doc, page, by_side(turn.sides))?;
    let touched: Vec<u32> = turn.parts.iter().map(|(id, _)| *id).chain(turn.moves.iter().map(|(id, _)| *id)).collect();
    crate::draw::settle(doc, before, page, &touched, &[])?;
    Ok(*doc != *before)
}
