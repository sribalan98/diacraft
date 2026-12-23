//! Works a page out once everything is on it: a page with positions keeps them, and one without has its processes laid out, each area under the one before it, its boundary events put on their
//! activities, its connectors routed and the page fitted round the drawing.

mod arranged;
mod unseen;

pub(super) use arranged::Arranged;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::model::{End, Link, LinkKind, Page, Point};
use diacraft_doc::{CellAddr, Connect, Connects, Document, Owner, Shape, ShapeRef, SheetRef};
use diacraft_layout::{Direction, Style};

use super::grid::{self, GAP};
use super::links::{self, Made};
use super::upright::{self, Message};
use crate::draw::container::swimlane::Created;
use crate::draw::drop_scale::recalculate;
use crate::draw::relayout::{self, Request, Routing};
use crate::draw::{Beside, MAX_SHIFT_SHAPES, page_mut, place_moved_ends};
use crate::graphpage::arrange::{Drawn, MARGIN, fit, part, route, to_margins, work_out};
use crate::graphpage::cells::put;
use crate::graphpage::node::pin;
use crate::graphpage::path::SAME;
use crate::stencil::length;

/// Most areas without a pool that are laid out, each with a reading of the page. The shapes of any past them stay in their grids.
const MOST_LAID_OUT: usize = 64;

/// The space between two boundary events of one activity, from middle to middle, in inches.
const EVENT_PITCH: f64 = 0.5;

/// The shapes of one process on a page without positions, as places in the page's list of shapes.
#[derive(Debug)]
struct Block {
    has_pool: bool,
    /// All of them: the parts of the pool and what stands in it, under it or without it.
    shapes: Vec<usize>,
    /// The `ID`s of those a layout places.
    flowing: Vec<u32>,
}

/// A page with everything on it, and what the arranging needs of how it was made.
#[derive(Debug)]
pub(super) struct Built {
    page: u32,
    links: Made,
    blocks: Vec<Block>,
    /// Each boundary event with its activity, how far along it stands from the activity's middle.
    attached: Vec<(usize, usize, f64)>,
    /// The message flows between a shape and a pool, on a page without positions.
    messages: Vec<Message>,
    /// Where each pool's frame is in the page's list of shapes, and where the first shape is that is no part of a pool.
    pools: (Vec<usize>, usize),
    /// The space between the ranks of a layout.
    between: f64,
}

/// A `Connect` row by its connector and which end it is of, with the shape that end is glued to.
type Glue = ((u32, Option<Arc<str>>), u32);

impl Built {
    /// `nodes` are the `ID`s of the page's shapes and `pools` what its pools are made of, the pools first in the page's list of shapes and the shapes after them.
    pub(super) fn new(id: u32, page: &Page, pools: &[Created], nodes: Vec<u32>, links: Made) -> Built {
        let mut starts = Vec::with_capacity(pools.len());
        let mut first = 0_usize;
        for pool in pools {
            let parts = pool.lanes.len().saturating_add(2);
            starts.push((first, parts));
            first = first.saturating_add(parts);
        }
        let blocks = page.areas.iter().map(|area| {
            let mut shapes: Vec<usize> = area.steps.iter().map(|step| step.node).chain(area.loose.iter().copied()).collect();
            shapes.sort_unstable();
            let flowing = shapes.iter().filter_map(|node| nodes.get(*node)).copied().collect();
            shapes.iter_mut().for_each(|node| *node = node.saturating_add(first));
            if let Some((start, parts)) = area.pool.and_then(|pool| starts.get(pool)) {
                shapes.extend(*start..start.saturating_add(*parts));
            }
            Block { has_pool: area.pool.is_some(), shapes, flowing }
        });
        let attached = grid::attached(page).into_iter().map(|(event, activity, along)| (event + first, activity + first, along)).collect();
        let blocks = blocks.collect();
        let (messages, between) = if page.areas.is_empty() { (Vec::new(), GAP) } else { (messages(page), grid::between_ranks(page)) };
        Built { page: id, blocks, links, attached, messages, pools: (starts.into_iter().map(|(start, _)| start).collect(), first), between }
    }

    fn drawn(&self) -> Drawn {
        let bundles: Vec<Vec<Beside>> = self.links.bundles.values().filter(|bundle| bundle.len() > 1).cloned().collect();
        Drawn { unrouted: self.links.unrouted.clone(), texts: self.links.texts.clone(), bundles, names: Vec::new() }
    }
}

/// Arranges the page `built`. `None` when the memory ran out.
///
/// The whole page is worked out once, when its shapes stand where they stay: it is the dearest step, and a shape's pin and size hold their numbers from when it is made. Before it and after it the
/// members that draw nothing are off the page ([`unseen`]).
pub(super) fn arrange(doc: &mut Document, built: &Built) -> Option<Arranged> {
    let page = built.page;
    if doc.page(page).is_none_or(|page| page.shapes.is_empty()) {
        return Some(Arranged::default());
    }
    let figures = built.pools.1..built.links.first;
    let mut drawn = built.drawn();
    let refused = if built.blocks.is_empty() { None } else { unseen::without(doc, page, figures.clone(), |doc| place(doc, built, &mut drawn)) };
    work_out(doc, page)?;
    unseen::without(doc, page, figures, |doc| join(doc, built, &drawn, refused))
}

/// Puts the shapes of a page without positions where they stay, and lays the message flows that can be straight, which leave `drawn` with it. → why a layout was not made.
fn place(doc: &mut Document, built: &Built, drawn: &mut Drawn) -> Option<String> {
    let page = built.page;
    let mut refused = lay_out(doc, built);
    let mut moved = stack(doc, built);
    for (event, activity, along) in &built.attached {
        moved.extend(stand_on(doc, page, *event, *activity, *along));
    }
    // The layout put the ends of the flows where the shapes stood then, and no evaluation moves a `_WALKGLUE` end: they follow the shapes that went elsewhere.
    if let Err(problem) = place_moved_ends(doc, page, &moved) {
        refused.get_or_insert(problem.message);
    }
    let laid = lay_messages(doc, built);
    drawn.unrouted.retain(|id| !laid.contains(id));
    drawn.bundles.iter_mut().for_each(|bundle| bundle.retain(|one| !laid.contains(&one.id)));
    drawn.bundles.retain(|bundle| bundle.len() > 1);
    if doc.page(page).is_some_and(|page| page.shapes.len() > MAX_SHIFT_SHAPES) {
        // The fit carries so many shapes and no more, so a page past that stands at its margins from the start.
        to_margins(doc, page, drawn, MARGIN);
    }
    refused
}

/// Routes the connectors of a page that is worked out, and fits a page without positions round the drawing. `refused` is why a layout was not made. `None` when the memory ran out.
fn join(doc: &mut Document, built: &Built, drawn: &Drawn, refused: Option<String>) -> Option<Arranged> {
    let page = built.page;
    let mut arranged = Arranged { left_unrouted: route(doc, page, &drawn.unrouted), refused };
    if built.blocks.is_empty() {
        part(doc, page, drawn);
        return Some(arranged);
    }
    if tie_to_links(doc, built)? {
        let last: Vec<u32> = built.links.on_links.iter().filter_map(|(at, _, _)| built.links.ids.get(*at)).copied().collect();
        route(doc, page, &last);
    }
    part(doc, page, drawn);
    if let Err(why) = fit(doc, page, drawn, MARGIN) {
        arranged.refused.get_or_insert(why);
    }
    Some(arranged)
}

/// Lays out each area that has no pool, by Re-Layout Page's flowchart from left to right. → why one of them was not.
fn lay_out(doc: &mut Document, built: &Built) -> Option<String> {
    let mut refused = None;
    let own = lend(doc, built);
    // One shape alone stands where it is.
    let blocks = built.blocks.iter().filter(|block| !block.has_pool && block.flowing.len() > 1);
    for (at, block) in blocks.enumerate() {
        if at >= MOST_LAID_OUT {
            refused.get_or_insert_with(|| format!("the file holds more than {MOST_LAID_OUT} processes without lanes"));
            break;
        }
        let before = doc.clone();
        for between in [built.between, GAP] {
            let request = Request {
                style: Style::Flowchart(Direction::LeftToRight),
                avenue: (between, GAP),
                cells: Vec::new(),
                routing: Routing::Everywhere(1.0, 1.0),
                resize_page: None,
                org: false,
                keep_glue: true,
                straight_bends: crate::draw::relayout::STRAIGHT_BENDS_AT_LANES,
            };
            let Err(problem) = relayout::relayout(doc, built.page, Some(&block.flowing), &request) else { break };
            *doc = before.clone();
            // Where a page cannot hold the space the names need, the usual space is tried.
            if between <= GAP {
                refused.get_or_insert(problem.message);
                break;
            }
        }
    }
    give_back(doc, built.page, &own);
    refused
}

/// Glues each connector of an event on an activity to the activity for the time of the layout, in which the event takes no part, so that what the event leads to comes after the activity. → the
/// glue as it was, for [`give_back`].
fn lend(doc: &mut Document, built: &Built) -> Vec<Glue> {
    let Some(page) = page_mut(doc, built.page) else { return Vec::new() };
    let id = |at: usize| page.shapes.get(at).map(|shape| shape.id);
    let on: HashMap<u32, u32> = built.attached.iter().filter_map(|(event, activity, _)| id(*event).zip(id(*activity))).collect();
    if on.is_empty() {
        return Vec::new();
    }
    let mut own = Vec::new();
    let lent = page.connects.iter().map(|row| match on.get(&row.to_sheet) {
        Some(activity) => {
            own.push(((row.from_sheet, row.from_cell.clone()), row.to_sheet));
            Connect { to_sheet: *activity, ..row.clone() }
        }
        None => row.clone(),
    });
    let lent: Vec<Connect> = lent.collect();
    page.connects = Connects::from_vec(lent);
    own
}

/// Glues the ends `own` to what they were glued to before [`lend`].
fn give_back(doc: &mut Document, page: u32, own: &[Glue]) {
    let own: HashMap<&(u32, Option<Arc<str>>), u32> = own.iter().map(|(end, to)| (end, *to)).collect();
    let Some(page) = page_mut(doc, page).filter(|_| !own.is_empty()) else { return };
    let rows = page.connects.iter().map(|row| match own.get(&(row.from_sheet, row.from_cell.clone())) {
        Some(to_sheet) => Connect { to_sheet: *to_sheet, ..row.clone() },
        None => row.clone(),
    });
    let rows: Vec<Connect> = rows.collect();
    page.connects = Connects::from_vec(rows);
}

fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name)?.value.as_ref()?.number()
}

/// The middle and the size of the shape at `at` in the list of the page `page`, whose pin is its middle.
fn frame(doc: &Document, page: u32, at: usize) -> Option<(Point, (f64, f64))> {
    let shape = doc.page(page)?.shapes.get(at)?;
    // An instance that has its master's size holds no size of its own.
    let master = || shape.master.and_then(|id| doc.master(id))?.shapes.get(0);
    let length = |name: &str| number(shape, name).or_else(|| number(master()?, name));
    Some(((length("PinX")?, length("PinY")?), (length("Width")?, length("Height")?)))
}

fn shape_at(doc: &mut Document, page: u32, at: usize) -> Option<&mut Shape> {
    page_mut(doc, page)?.shapes.get_mut(at).map(Arc::make_mut)
}

/// Puts the middle of the shape at `at` in the list of the page `page` at `to`. → its `ID`, when that is somewhere else.
fn move_to(doc: &mut Document, page: u32, at: usize, to: Point) -> Option<u32> {
    let was = frame(doc, page, at).map(|(centre, _)| centre);
    let shape = shape_at(doc, page, at)?;
    pin(shape, to);
    let stayed = was.is_some_and(|was| (was.0 - to.0).abs() <= SAME && (was.1 - to.1).abs() <= SAME);
    (!stayed).then_some(shape.id)
}

/// Moves the areas so that each starts under the one before it, at the same left edge, whatever the layout made of them. → the `ID`s of the shapes that moved.
fn stack(doc: &mut Document, built: &Built) -> BTreeSet<u32> {
    let mut moved = BTreeSet::new();
    let mut top = 0.0;
    for block in &built.blocks {
        let boxes: Vec<(usize, Point, (f64, f64))> =
            block.shapes.iter().filter_map(|at| frame(doc, built.page, *at).map(|(centre, size)| (*at, centre, size))).collect();
        let edge = |least: f64, value: f64| least.min(value);
        let left = boxes.iter().map(|(_, centre, size)| centre.0 - size.0 / 2.0).fold(f64::INFINITY, edge);
        let high = boxes.iter().map(|(_, centre, size)| centre.1 + size.1 / 2.0).fold(f64::NEG_INFINITY, f64::max);
        let low = boxes.iter().map(|(_, centre, size)| centre.1 - size.1 / 2.0).fold(f64::INFINITY, edge);
        if !(left.is_finite() && high.is_finite() && low.is_finite()) {
            continue;
        }
        let by = (-left, top - high);
        for (at, centre, _) in boxes {
            moved.extend(move_to(doc, built.page, at, (centre.0 + by.0, centre.1 + by.1)));
        }
        top += low - high - GAP;
    }
    moved
}

/// Puts the event at `event` on the lower edge of the activity at `activity`, `along` from its middle. → its `ID`, if it moved.
fn stand_on(doc: &mut Document, page: u32, event: usize, activity: usize, along: f64) -> Option<u32> {
    let (centre, size) = frame(doc, page, activity)?;
    move_to(doc, page, event, (centre.0 + along, centre.1 - size.1 / 2.0))
}

/// Puts each end that is on another connector at the middle of it, now that it has its route, and works out what reads it. → whether there was one, `None` when the memory ran out.
fn tie_to_links(doc: &mut Document, built: &Built) -> Option<bool> {
    let mut moved = Vec::new();
    for (at, is_begin, other) in &built.links.on_links {
        let place = |link: usize| built.links.first.saturating_add(link);
        let middle = doc.page(built.page).and_then(|page| page.shapes.get(place(*other))).and_then(|shape| links::middle(shape));
        if let (Some(middle), Some(shape)) = (middle, shape_at(doc, built.page, place(*at))) {
            let (x, y) = if *is_begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") };
            let sheet = Arc::make_mut(&mut shape.sheet);
            put(sheet, x, length(middle.0));
            put(sheet, y, length(middle.1));
            let of = ShapeRef { owner: Owner::Page(built.page), path: vec![u32::try_from(place(*at)).ok()?] };
            moved.extend([x, y].map(|name| (SheetRef::Shape(of.clone()), CellAddr::direct(name))));
        }
    }
    recalculate(doc, built.page, moved).ok()?;
    Some(!built.links.on_links.is_empty())
}

/// The message flows of `page` between a shape and a pool.
fn messages(page: &Page) -> Vec<Message> {
    let flows = page.links.iter().enumerate().filter(|(_, link)| link.kind == LinkKind::Message);
    let between = |(link, flow): (usize, &Link)| match (flow.from, flow.to) {
        (End::Node(shape), End::Pool(pool)) => Some(Message { link, shape, pool, is_from_shape: true }),
        (End::Pool(pool), End::Node(shape)) => Some(Message { link, shape, pool, is_from_shape: false }),
        _ => None,
    };
    flows.filter_map(between).collect()
}

/// Lays the message flows straight that can be. → their `ID`s.
fn lay_messages(doc: &mut Document, built: &Built) -> HashSet<u32> {
    if built.messages.is_empty() {
        return HashSet::new();
    }
    let (pools, first) = &built.pools;
    let boxes = |places: &mut dyn Iterator<Item = usize>| places.map(|at| frame(doc, built.page, at)).collect::<Option<Vec<_>>>();
    let Some((shapes, pools)) = boxes(&mut (*first..built.links.first)).zip(boxes(&mut pools.iter().copied())) else { return HashSet::new() };
    let mut laid = HashSet::new();
    for (link, from, to) in upright::paths(&built.messages, &shapes, &pools) {
        if let (Some(id), Some(shape)) = (built.links.ids.get(link), shape_at(doc, built.page, built.links.first.saturating_add(link))) {
            links::lay_straight(shape, from, to);
            laid.insert(*id);
        }
    }
    laid
}

/// How far from its activity's middle the event at `place` of `count` on it stands.
#[expect(clippy::cast_precision_loss, reason = "a page holds at most MAX_NODES boundary events, exact in f64")]
pub(super) fn along_activity(place: usize, count: usize) -> f64 {
    (place as f64 + 1.0 - (count as f64 + 1.0) / 2.0) * EVENT_PITCH
}
