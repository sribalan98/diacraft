//! Where everything on a page stands before a layout moves it: where the file says, or, for a page without positions, each process in an area of its own, a pool's steps in columns by how far
//! they are along and in rows by their lane.

mod pool_frame;

pub(super) use pool_frame::PoolFrame;

use diacraft_bpmn::model::{Area, Frame, Kind, Node, Page, Place, Point, Pool};

use super::arrange::along_activity;
use super::rows;
use crate::draw::container::BAND_INCHES;
use crate::stencil::find_master;

/// The space between two columns, and between an area and the next, in inches.
pub(super) const GAP: f64 = 0.5;

/// The space between two steps in one lane and one column.
const STACK_GAP: f64 = 0.25;

/// The space between the strips of a pool and its first column, and after its last.
const END_SPACE: f64 = 0.25;

/// The space a lane has beside its tallest column, half above it and half under it, and the least a lane is thick.
const LANE_SPACE: f64 = 0.5;
const LEAST_LANE: f64 = 1.25;

/// How far the name of an event, a gateway or a data element reaches under its shape, and how wide its block is.
const NAME_DEPTH: f64 = 0.44;
const NAME_WIDTH: f64 = 1.2;

/// How wide a letter of such a name is taken to be.
const LETTER: f64 = 0.06;

/// The size of a shape whose master is not there, which no build lacks.
const PLAIN_SIZE: (f64, f64) = (1.0, 0.75);

/// Where everything on a page stands, in the order of the page's lists.
#[derive(Debug, Default)]
pub(super) struct Frames {
    pub(super) pools: Vec<PoolFrame>,
    pub(super) nodes: Vec<Frame>,
    /// Whether each shape has the size its master drops with, so that nothing is to be written of it.
    pub(super) is_usual: Vec<bool>,
}

/// The columns of a pool: the steps of each lane at each rank, how wide each column is and where it starts, and how long the pool is for them.
#[derive(Debug, Default)]
struct Columns {
    /// The lane and the rank of each stack, its steps from the top and how high it is, names and spaces counted.
    stacks: Vec<((usize, usize), Vec<usize>, f64)>,
    /// The left edge and the width of each column, by rank.
    columns: std::collections::BTreeMap<usize, (f64, f64)>,
    length: f64,
}

impl Columns {
    /// `between` is the space between two columns.
    fn of(page: &Page, area: &Area, sizes: &[(f64, f64)], between: f64) -> Columns {
        let mut stacks: std::collections::BTreeMap<(usize, usize), (Vec<usize>, f64)> = Default::default();
        let mut columns: std::collections::BTreeMap<usize, (f64, f64)> = Default::default();
        for step in &area.steps {
            let Some((node, size)) = page.nodes.get(step.node).zip(sizes.get(step.node)) else { continue };
            let room = room(node, *size);
            let column = columns.entry(step.rank).or_default();
            column.1 = column.1.max(room.0);
            let (stack, height) = stacks.entry((step.lane, step.rank)).or_default();
            *height += room.1 + if stack.is_empty() { 0.0 } else { STACK_GAP };
            stack.push(step.node);
        }
        // The strip of the pool's name, then the one of the lanes' headings.
        let mut at = 2.0 * BAND_INCHES + END_SPACE;
        for (left, width) in columns.values_mut() {
            *left = at;
            at += *width + between;
        }
        let length = at - if columns.is_empty() { 0.0 } else { between } + END_SPACE;
        Columns { stacks: stacks.into_iter().map(|(place, (stack, height))| (place, stack, height)).collect(), columns, length }
    }
}

/// The size the master called `id` drops with.
fn usual(id: &str) -> (f64, f64) {
    find_master(id).map_or(PLAIN_SIZE, |master| (master.width, master.height))
}

fn hanging(corner: Point, size: (f64, f64)) -> Frame {
    Frame { centre: (corner.0 + size.0 / 2.0, corner.1 - size.1 / 2.0), size }
}

pub(super) fn frames(page: &Page) -> Frames {
    if page.areas.is_empty() {
        return Frames {
            pools: page.pools.iter().map(placed_pool).collect(),
            nodes: page.nodes.iter().map(placed).collect(),
            is_usual: page.nodes.iter().map(|node| !matches!(node.place, Place::At(_))).collect(),
        };
    }
    open(page)
}

fn placed(node: &Node) -> Frame {
    let size = usual(rows::master(node));
    match node.place {
        Place::At(frame) => frame,
        Place::Corner(corner) => hanging(corner, size),
        Place::Open => Frame { centre: (0.0, 0.0), size },
    }
}

#[expect(clippy::cast_precision_loss, reason = "a pool holds at most MAX_LANES lanes, exact in f64")]
fn placed_pool(pool: &Pool) -> PoolFrame {
    let frame = match pool.place {
        Place::At(frame) => frame,
        Place::Corner(corner) => hanging(corner, usual("bpmn.pool")),
        Place::Open => hanging((0.0, 0.0), usual("bpmn.pool")),
    };
    let (along, across) = if pool.is_vertical { (frame.size.1, frame.size.0) } else { frame.size };
    let count = pool.lanes.len().max(1) as f64;
    let is_said = pool.lanes.iter().all(|lane| lane.thickness > 0.0);
    let lanes = pool.lanes.iter().map(|lane| if is_said { lane.thickness } else { across / count }).collect();
    // A pool too short for its strip keeps half of it for its lanes.
    let strip = pool.strip.unwrap_or(BAND_INCHES).min(along / 2.0);
    PoolFrame { frame, strip, lanes, is_vertical: pool.is_vertical }
}

/// Whether the name of a shape of this kind stands under it.
fn is_named_below(kind: &Kind) -> bool {
    matches!(kind, Kind::Event { .. } | Kind::Gateway(_) | Kind::Data { .. } | Kind::Store | Kind::Message)
}

/// The room a shape takes in a column: its own size, and that of the name under it.
#[expect(clippy::cast_precision_loss, reason = "a BPMN label holds at most MAX_TEXT_CHARS characters, exact in f64")]
fn room(node: &Node, size: (f64, f64)) -> (f64, f64) {
    let text = node.label.text.trim();
    if text.is_empty() || !is_named_below(&node.kind) {
        return size;
    }
    let letters = text.lines().map(|line| line.chars().count()).max().unwrap_or(0);
    (size.0.max((letters as f64 * LETTER).min(NAME_WIDTH)), size.1 + NAME_DEPTH)
}

/// The places of a page without positions, the first area at the origin and each under the one before it.
fn open(page: &Page) -> Frames {
    let sizes: Vec<(f64, f64)> = page.nodes.iter().map(|node| usual(rows::master(node))).collect();
    let mut made = Frames {
        pools: page.pools.iter().map(placed_pool).collect(),
        nodes: sizes.iter().map(|size| Frame { centre: (0.0, 0.0), size: *size }).collect(),
        is_usual: vec![true; sizes.len()],
    };
    // Every pool is drawn first as long as what stands in it, for one that holds nothing is as long as the longest.
    let between = between_ranks(page);
    let columns: Vec<Columns> = page.areas.iter().map(|area| Columns::of(page, area, &sizes, between)).collect();
    let is_empty = |area: &Area| area.steps.is_empty();
    let least = usual("bpmn.pool").0;
    let longest = page.areas.iter().zip(&columns).filter(|(area, _)| area.pool.is_some() && !is_empty(area)).map(|(_, columns)| columns.length);
    let longest = longest.fold(least, f64::max);
    let mut top = 0.0;
    for (area, columns) in page.areas.iter().zip(&columns) {
        let bottom = match area.pool {
            Some(pool) => {
                let length = if is_empty(area) { longest } else { columns.length };
                stand_in_pool(page, area, columns, (pool, length, top), &mut made)
            }
            None => stand_in_grid(area, top, &mut made),
        };
        top = bottom - GAP;
    }
    for (event, activity, along) in attached(page) {
        let on = made.nodes.get(activity).map(|frame| (frame.centre.0 + along, frame.centre.1 - frame.size.1 / 2.0));
        if let Some((frame, centre)) = made.nodes.get_mut(event).zip(on) {
            frame.centre = centre;
        }
    }
    made
}

/// The boundary events of a page without positions, each with its activity and how far from the activity's middle it stands.
pub(super) fn attached(page: &Page) -> Vec<(usize, usize, f64)> {
    let mut on: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for (event, node) in page.nodes.iter().enumerate() {
        if let Some(activity) = node.attached {
            on.entry(activity).or_default().push(event);
        }
    }
    let along = |(activity, events): (usize, Vec<usize>)| {
        let count = events.len();
        events.into_iter().enumerate().map(move |(place, event)| (event, activity, along_activity(place, count)))
    };
    on.into_iter().flat_map(along).collect()
}

/// The space between two columns: [`GAP`], or more where the name of a flow needs it to stand clear of the steps and of the arrowhead.
pub(super) fn between_ranks(page: &Page) -> f64 {
    super::links::way(page).max(GAP)
}

/// Puts the pool `pool` with its upper left corner at (0, `top`), `length` long, its steps in it and its data in a row under it. → the bottom of the area.
fn stand_in_pool(page: &Page, area: &Area, columns: &Columns, (pool, length, top): (usize, f64, f64), made: &mut Frames) -> f64 {
    let count = page.pools.get(pool).map_or(1, |pool| pool.lanes.len().max(1));
    let mut lanes = vec![LEAST_LANE; count];
    for ((lane, _), _, height) in &columns.stacks {
        if let Some(thickness) = lanes.get_mut(*lane) {
            *thickness = thickness.max(height + LANE_SPACE);
        }
    }
    for ((lane, rank), stack, height) in &columns.stacks {
        let middle = lanes.iter().take(*lane).sum::<f64>() + lanes.get(*lane).copied().unwrap_or_default() / 2.0;
        let (left, width) = columns.columns.get(rank).copied().unwrap_or_default();
        // A lone step stands in the middle of its lane, its name under it, so that the flow along a lane is level.
        let lone = if let [only] = stack.as_slice() { made.nodes.get(*only).map(|frame| frame.size.1) } else { None };
        let mut at = top - middle + lone.unwrap_or(*height) / 2.0;
        for node in stack {
            let Some((frame, drawn)) = made.nodes.get_mut(*node).zip(page.nodes.get(*node)) else { continue };
            frame.centre = (left + width / 2.0, at - frame.size.1 / 2.0);
            at -= room(drawn, frame.size).1 + STACK_GAP;
        }
    }
    let thick: f64 = lanes.iter().sum();
    let bottom = top - thick;
    if let Some(held) = made.pools.get_mut(pool) {
        held.frame = hanging((0.0, top), (length, thick));
        (held.strip, held.lanes) = (BAND_INCHES, lanes);
    }
    let (mut left, mut lowest) = (0.0, bottom);
    for node in &area.loose {
        let Some((frame, drawn)) = made.nodes.get_mut(*node).zip(page.nodes.get(*node)) else { continue };
        let (width, height) = room(drawn, frame.size);
        frame.centre = (left + width / 2.0, bottom - GAP - frame.size.1 / 2.0);
        left += width + GAP;
        lowest = lowest.min(bottom - GAP - height);
    }
    lowest
}

/// Puts the shapes of `area`, which has no pool, in a grid read as a page is, in the order of the file, its upper left corner at (0, `top`). → the bottom of the area.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "an area holds at most MAX_NODES shapes, exact in f64, and its grid's column count fits usize"
)]
fn stand_in_grid(area: &Area, top: f64, made: &mut Frames) -> f64 {
    let mut all: Vec<usize> = area.steps.iter().map(|step| step.node).chain(area.loose.iter().copied()).collect();
    all.sort_unstable();
    let largest = all
        .iter()
        .filter_map(|node| made.nodes.get(*node))
        .fold((0.0_f64, 0.0_f64), |most, frame| (most.0.max(frame.size.0), most.1.max(frame.size.1)));
    let pitch = (largest.0 + GAP, largest.1 + GAP);
    let columns = (all.len() as f64).sqrt().ceil().max(1.0) as usize;
    for (at, node) in all.iter().enumerate() {
        if let Some(frame) = made.nodes.get_mut(*node) {
            let (column, row) = (at % columns, at / columns);
            frame.centre = (column as f64 * pitch.0 + largest.0 / 2.0, top - row as f64 * pitch.1 - largest.1 / 2.0);
        }
    }
    top - all.len().div_ceil(columns) as f64 * pitch.1 + GAP
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/grid/tests.rs"]
mod tests;
