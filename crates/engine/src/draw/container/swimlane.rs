//! The Cross-Functional Flowchart: a frame that holds a list of lanes and a list of phases, made, added to, reordered, resized, turned and labelled.
//! The rules are in `docs/commands/containers.md` "Swimlanes".
//! The layout is `lists.rs`'s, the direction [`super::swimlane_direction`]'s and the shapes
//! `stencil/families/drawn/swimlane.rs`'s.
//!
//! The model is the ShapeSheet alone (B1): the frame holds the two lists
//! under code 1, a list holds its lanes or phases under 2 in order, a lane holds its shapes under 1, and each names its holder back. A shape is a
//! part of a structure by its `User.DiaCraftSwimlane` row; `LISTMEMBERCOUNT`, `LISTORDER` and `LISTSHEETREF` read the same cells.

mod create_phases;
mod phase_split;
mod turn_phases;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, MAX_SHAPES_PER_PAGE, Shape, Value};

use super::lists::{
    Anchor, Dir, MAX_LIST_MEMBERS, MIN_INCHES, PHASE_BAND_INCHES, Role, Screen, Structure, Trigger, direction,
    frame_margin as frame_reference_margin, is_pool, mirrored_side, outline_of, relayout, right_to_left, role, structure_of,
};
use super::membership::Graph;
use super::page::{Page, Rect, Unique};
use super::settings::{BAND_INCHES, Settings};
use super::swimlane_pool::Pool;
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, Ties};
use crate::draw::{Problem, checked, layers, page_mut, page_stats, require_page, units_per_inch};
use crate::stencil::Units;
use crate::stencil::container::Side;
use crate::stencil::swimlane::{LANE_LABEL, Part, XF_BAND_MM, XF_MARGIN_MM, lane_shape, list_shape, phase_shape, pool_lane_shape, run_right_to_left};

/// The most lanes, and the most phases, one command makes or a structure is given (a list is laid out up to [`MAX_LIST_MEMBERS`]).
pub(crate) const MAX_NEW: usize = 256;

/// The thickness of a lane made with none said, in paper inches.
pub(crate) const DEFAULT_THICKNESS_INCHES: f64 = 1.25;

/// The room a Fit to Contents leaves round what a lane holds, in paper inches.
pub(super) const LANE_MARGIN_INCHES: f64 = 0.1;

/// The label a lane of a pool has until a person types another (the cross-functional flowchart's is `Function`).
pub(crate) const POOL_LANE_LABEL: &str = "Lane";

/// The most characters of a label that `swimlane.info` tells.
const MAX_LABEL_CHARS: usize = 256;

/// The most parts of a label's text that are walked: a part that is no characters (a field, a marker, a line of formatting) is walked for a step like any other, and a text of a million of
/// them is read as far as this and no further.
const MAX_LABEL_PARTS: usize = 1_024;

/// A structure to make.
#[derive(Clone, Copy, Debug)]
pub struct Create<'a> {
    /// How the lanes lie: one under the next (`Down`, horizontal lanes) or side by side (`Across`, vertical lanes).
    pub dir: Dir,
    pub lanes: usize,
    /// How many phases (none for no phase list).
    pub phases: usize,
    /// The top left corner of the first lane, on the page, in drawing units (y up).
    pub left: f64,
    pub top: f64,
    /// How long every lane is, and how thick, in drawing units.
    pub length: f64,
    pub thickness: f64,
    pub lane_label: &'a str,
    pub phase_label: &'a str,
    /// Each lane's own title, the first lanes first (the tab's Page copies them); a lane past the end of the list takes `lane_label`.
    pub lane_labels: &'a [&'a str],
    /// Each lane's own thickness in drawing units, the first lanes first; a lane past the end of the list takes `thickness`.
    pub thicknesses: &'a [f64],
    /// The margin round the frame's lists and round what each lane holds, in paper inches, for the new frame and every new lane (R260 "A new lane's margin, and the margin Insert > Page
    /// gives"); `None` for a new structure's starting margin, [`new_frame_margin_inches`].
    pub margin: Option<f64>,
    /// How thick the band of the phases' titles is, in paper inches, from `PHASE_BAND_LIMITS` (the structure keeps it); `None` for the usual one,
    /// [`PHASE_BAND_INCHES`].
    pub phase_band: Option<f64>,
    /// The `ID` the session's high-water mark keeps new shapes above.
    pub above: u32,
}

/// What a structure made is made of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Created {
    pub frame: u32,
    pub lane_list: u32,
    pub lanes: Vec<u32>,
    pub phase_list: Option<u32>,
    pub phases: Vec<u32>,
}

/// A pool to make: a frame with the pool's name in a strip on the left, and one lane.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PoolCreate<'a> {
    /// The pool's left edge and top edge on the page, in drawing units (y up).
    pub left: f64,
    pub top: f64,
    /// The pool's width and height, in drawing units: the lane is the rest after the strip.
    pub width: f64,
    pub height: f64,
    /// The drawing units that one inch of the size's own measure is: 1 for the master's size within the range of eight of the page's scale (a master is drawn at 1:1, so a drawing unit is
    /// its inch), and the page's drawing units to a paper inch for its size on paper beyond it (`draw::drop_scale::built_in_fit`). **The least a lane may be (0.4 inch) is held to the size in
    /// this unit**: a pool of 2 drawing units at 1:8 is a quarter inch on paper, and 0.4 times the 8 drawing units to a paper inch is more than it has.
    pub inch: f64,
    pub name: &'a str,
    pub lane_label: &'a str,
    /// The `ID` the session's high-water mark keeps new shapes above.
    pub above: u32,
}

/// Where a lane or a phase is put next to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Before,
    After,
}

/// A lane or phase that was added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inserted {
    pub id: u32,
    pub list: u32,
    /// Its place in the list, from 0.
    pub index: usize,
    /// The list of phases that was made for it, when the structure had none; and the phases then made.
    pub made: Option<Created>,
}

/// What `swimlane.resize` is asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sizes {
    /// A lane's thickness, or a phase's width, in drawing units.
    pub size: Option<f64>,
    /// The length of the lanes, in drawing units.
    pub length: Option<f64>,
}

/// One lane of a structure, as a command reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct PartInfo {
    pub id: u32,
    /// A lane's thickness or a phase's width, in paper inches.
    pub size: f64,
    pub heading: Side,
    pub text: String,
    /// The box on the page in paper inches: left, bottom, right, top.
    pub rect: Option<[f64; 4]>,
}

/// A structure, as `swimlane.info` reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureInfo {
    /// Whether the frame is a pool's.
    pub pool: bool,
    pub frame: Option<u32>,
    pub lane_list: u32,
    pub phase_list: Option<u32>,
    pub dir: Dir,
    /// Whether it runs from right to left.
    pub right_to_left: bool,
    /// The length of the lanes, in paper inches.
    pub length: f64,
    /// The structure's margin, in paper inches: the frame's `User.visMargins` as the Margins menu marks it, and 0 for a structure with no frame.
    pub margin: f64,
    /// The frame's box (or the list of lanes', when there is no frame) in paper inches: left, bottom, right, top.
    pub rect: Option<[f64; 4]>,
    pub lanes: Vec<PartInfo>,
    pub phases: Vec<PartInfo>,
    /// The style its frame names: one of the table's ids, or `None` for a frame that names none (a pool, another program's).
    pub style: Option<&'static str>,
}

fn least_words(what: &str) -> Problem {
    Problem::bad(format!("{what} must be at least {MIN_INCHES} inch"))
}

/// The side a lane's label is on when it has not been rotated: the left of a lane that lies across the page, the top of one that lies down it.
pub(super) fn lane_side(dir: Dir) -> Side {
    match dir {
        Dir::Down => Side::Left,
        Dir::Across => Side::Top,
    }
}

/// The side a phase's label is on: the top of a band along the top, the left of one along the left.
fn phase_side(dir: Dir) -> Side {
    match dir {
        Dir::Down => Side::Top,
        Dir::Across => Side::Left,
    }
}

/// A part to make: its box `b`, its heading's side, the thickness of its strip and the margin round its members, its label, and the drawing units to a paper inch.
pub(super) fn part<'a>(id: u32, b: Screen, side: Side, (band, margin, inch): (f64, f64, f64), text: &'a str) -> Part<'a> {
    let r = b.rect();
    Part { id, centre: r.centre(), size: (r.width().max(1.0e-3), r.height().max(1.0e-3)), side, band, margin, text, inch }
}

/// The strip and the margin of a new lane of a cross-functional flowchart, in drawing units where a paper inch is `k` of them (M12 and M18). The margin is 0.25 in in a
/// US-units drawing and 7.5 mm in a metric one (the metric value is our reading), as the frame's is.
fn lane_measures(k: f64, units: Units) -> (f64, f64) {
    let margin = match units {
        Units::Metric => XF_MARGIN_MM / 25.4 * k,
        Units::Us => 0.25 * k,
    };
    (XF_BAND_MM / 25.4 * k, margin)
}

/// The margin of a new structure's frame round its lists, **in paper inches**: 0.25 in in a US-units drawing and 7.5 mm in a metric one (the container
/// references choose by the drawing's units the same way). The one rule: `swimlane.create` writes it, and the Cross-Functional Flowchart tab's Page caps the copied frame by it.
pub fn new_frame_margin_inches(units: Units) -> f64 {
    match units {
        Units::Metric => XF_MARGIN_MM / 25.4,
        Units::Us => 0.25,
    }
}

/// [`new_frame_margin_inches`] in drawing units where a paper inch is `k` of them.
fn frame_margin(k: f64, units: Units) -> f64 {
    new_frame_margin_inches(units) * k
}

/// The height of a new structure's frame heading, its `User.visHeadingHeight`, in drawing units where a paper inch is `k` of them ("The frame's heading
/// height"): 0.5 in in a US-units drawing, as measured on a new frame, and 10 mm in a metric one (the reading: the metric stencil's own value, M12), chosen by
/// the drawing's units as [`frame_margin`] chooses the margin.
fn frame_heading(k: f64, units: Units) -> f64 {
    match units {
        Units::Metric => XF_BAND_MM / 25.4 * k,
        Units::Us => 0.5 * k,
    }
}

/// Puts the ties on the shape's `Relationships` cell (nothing when it has none).
pub(super) fn set_ties(shape: &mut Shape, ties: &Ties) {
    let source = ties.print();
    if source == "SUM()" {
        return;
    }
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Relationships"), Cell::with_formula(&source, Some(Value::from_text("0"))));
}

/// The boxes of a list of `n` phases that lie along the lanes: a band of `band` along the first side of the lanes' box `lanes` (above them for `Dir::Down`, left of them for `Dir::Across`), the
/// phases of the widths `widths` one after the other. → each phase's box, and the box of the band.
fn band_boxes(dir: Dir, lanes: Screen, band: f64, widths: &[f64]) -> (Vec<Screen>, Option<Screen>) {
    let mut at = 0.0_f64;
    let mut all: Option<Screen> = None;
    let mut out = Vec::with_capacity(widths.len());
    for w in widths {
        let b = match dir {
            Dir::Down => Screen { l: lanes.l + at, t: lanes.t - band, r: lanes.l + at + w, b: lanes.b },
            Dir::Across => Screen { l: lanes.l - band, t: lanes.t + at, r: lanes.r, b: lanes.t + at + w },
        };
        at += w;
        all = Some(all.map_or(b, |a| a.union(b)));
        out.push(b);
    }
    (out, all)
}

/// Makes a structure on page `page` (`swimlane.create`): the frame, the list of lanes and the lanes, and, for `phases` more than none, the list of phases and the phases, all at the back of the
/// page, the frame furthest back (the lanes are in front of the phases, so that a click in a lane reaches it).
pub fn create(doc: &mut Document, page: u32, req: Create<'_>) -> Result<Created, Problem> {
    let paper = units_per_inch(doc, page);
    create_in_unit(doc, page, req, paper)
}

/// [`create`] whose sizes are measured in `unit` drawing units to an inch: the paper inch of a command, and a master's own inch for a drop within the range of eight of the page's scale
/// (`draw::drop_scale::built_in_fit`), so that the least a lane may be, its heading strip and its margin are held to the size in its own measure, as a pool's are.
pub(crate) fn create_in_unit(doc: &mut Document, page: u32, req: Create<'_>, unit: f64) -> Result<Created, Problem> {
    require_page(doc, page)?;
    super::super::text_edit::check_text(req.lane_label)?;
    super::super::text_edit::check_text(req.phase_label)?;
    if req.lanes == 0 || req.lanes > MAX_NEW {
        return Err(Problem::bad(format!("`lanes` must be from 1 to {MAX_NEW}")));
    }
    if req.lane_labels.len() > req.lanes {
        return Err(Problem::bad(format!("`labels` holds {} titles, more than the {} lanes", req.lane_labels.len(), req.lanes)));
    }
    if req.thicknesses.len() > req.lanes {
        return Err(Problem::bad(format!("`thicknesses` holds {} thicknesses, more than the {} lanes", req.thicknesses.len(), req.lanes)));
    }
    for label in req.lane_labels {
        super::super::text_edit::check_text(label)?;
    }
    if req.phases > MAX_NEW {
        return Err(Problem::bad(format!("`phases` must be at most {MAX_NEW}")));
    }
    let k = if unit.is_finite() && unit > 0.0 { unit } else { units_per_inch(doc, page) };
    let (left, top) = (checked("x", req.left)?, checked("y", req.top)?);
    let (length, thickness) = (checked("length", req.length)?, checked("thickness", req.thickness)?);
    let measures = create_phases::measure(&req, k)?;
    let mut layout = create_phases::lay_out(doc, page, &req, k, &measures, (left, top), (length, thickness))?;
    let frame_ties = create_phases::frame_list_ties(&layout);
    create_phases::build_frame(doc, page, k, &mut layout, frame_ties);
    create_phases::add_lists(doc, page, &req, k, &mut layout)?;
    create_phases::apply_style(doc, page, &layout, k)?;
    Ok(Created {
        frame: layout.frame_id,
        lane_list: layout.lane_list_id,
        lanes: layout.lane_ids,
        phase_list: layout.phase_list_id,
        phases: layout.phase_ids,
    })
}

/// Makes a pool on page `page` (ours: a pool is a frame whose label is separated from its contents by a line and which holds lanes on the swimlane
/// structure): the frame, with its heading on the left and its name in it, a list of lanes and one lane, all at the back of the page. The frame is the box of its list and a strip of the
/// heading's thickness on the left; the lane has no line between its label and its contents (DD11).
pub(crate) fn create_pool(doc: &mut Document, page: u32, req: PoolCreate<'_>) -> Result<Created, Problem> {
    require_page(doc, page)?;
    super::super::text_edit::check_text(req.name)?;
    super::super::text_edit::check_text(req.lane_label)?;
    let k = units_per_inch(doc, page);
    let (left, top) = (checked("x", req.left)?, checked("y", req.top)?);
    let (width, height) = (checked("width", req.width)?, checked("height", req.height)?);
    let strip = BAND_INCHES * k;
    // A unit that is no length (it is the caller's) is the page's.
    let inch = if req.inch.is_finite() && req.inch > 0.0 { req.inch } else { k };
    if width < strip + MIN_INCHES * inch {
        return Err(least_words("`width`"));
    }
    if height < MIN_INCHES * inch {
        return Err(least_words("`height`"));
    }
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count.saturating_add(3) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let pool = Pool { dir: Dir::Down, left, top, width, height, strip, name: req.name, lanes: vec![(req.lane_label, height)], inch: k };
    let made = highest.max(req.above).checked_add(1).and_then(|first| super::swimlane_pool::shapes(&pool, first));
    let (shapes, created) = made.ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let list_of_shapes = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    for (at, shape) in shapes.into_iter().enumerate() {
        list_of_shapes.insert_shape(at, Arc::new(shape)).map_err(|_| Problem::failed("the page's list of shapes is too long"))?;
    }
    Ok(created)
}

/// The structure of the first list of lanes the page holds that DiaCraft lays out, for a command that names no shape.
fn first_structure(page: &Page<'_>) -> Result<Option<Structure>, Problem> {
    for id in &page.containers {
        if role(page, *id)? == Role::Lanes
            && direction(page, *id)?.is_some()
            && let Some(s) = structure_of(page, *id)?
        {
            return Ok(Some(s));
        }
    }
    Ok(None)
}

fn none_words() -> Problem {
    Problem::bad(
        "the page has no swimlanes: `swimlane.create` makes a structure of lanes (File > New > Cross-Functional Flowchart starts a drawing with one)",
    )
}

fn not_part(id: u32) -> Problem {
    Problem::bad(format!("shape {id} is not a part of a cross-functional flowchart (a frame, a list, a lane or a phase)"))
}

/// The structure for a command that names `target`, or the page's first when it names none.
pub(super) fn structure_for(page: &Page<'_>, target: Option<u32>) -> Result<Structure, Problem> {
    match target {
        Some(id) => {
            if !page.has(id) {
                return Err(Problem::bad(format!("page {} has no shape {id}", page.id)));
            }
            structure_of(page, id)?.ok_or_else(|| not_part(id))
        }
        None => first_structure(page)?.ok_or_else(none_words),
    }
}

/// Puts the members of the list `list` in the order `order`.
pub(super) fn set_order(doc: &mut Document, page: u32, list: u32, order: &[u32]) -> Result<(), Problem> {
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        graph.list_order_unlocked(&p, list, order)?;
        graph
    };
    graph.write(doc, page)?;
    Ok(())
}

/// Writes the box `to` for the shape `id` and settles the page, so that what the next read of the page finds is the box (a read of a derived cell before the recalculation finds the old size):
/// the cells of the frame, the outline made again for the size, and one recalculation.
fn write_box(doc: &mut Document, page: u32, id: u32, to: Rect) -> Result<(), Problem> {
    let outline = {
        let p = Page::read(doc, page)?;
        outline_of(&p, id)?
    };
    let before = doc.clone();
    crate::draw::shapes::resize_cells(doc, page, id, to.x0, to.y0, to.width(), to.height())?;
    if let Some((at, style, side, band)) = outline {
        super::regeometry(doc, page, at, style, side, (to.width(), to.height()), band)?;
    }
    crate::draw::settle(doc, &before, page, &[id], &[])
}

/// The place in the page's list after the last of the shapes among `ids` (and after `floor`): where a new shape goes, at the back with the structure and in front of what it lies on.
fn after_all(p: &Page<'_>, ids: &[u32], floor: u32) -> usize {
    ids.iter().chain(std::iter::once(&floor)).filter_map(|id| p.at(*id)).max().map_or(0, |at| at + 1)
}

fn insert_at(doc: &mut Document, page: u32, at: usize, shape: Shape) -> Result<(), Problem> {
    let list = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let at = at.min(list.shapes.len());
    list.insert_shape(at, Arc::new(shape)).map_err(|_| Problem::failed("the page's list of shapes is too long"))
}

/// A lane added to a structure (`swimlane.insert`). `target` is a lane (the new one goes before or after it), another part of the structure (it goes at the end), or none (the page's first
/// structure, at the end).
pub(crate) fn insert_lane(doc: &mut Document, page: u32, target: Option<u32>, place: Place, label: &str, above: u32) -> Result<Inserted, Problem> {
    require_page(doc, page)?;
    super::super::text_edit::check_text(label)?;
    let (s, index, new, at, list_id, strip) = {
        let p = Page::read(doc, page)?;
        let units = Units::of_page(doc, page);
        let s = structure_for(&p, target)?;
        // A lane put into a pool has no line beside its label, and the pool's own label for a lane unless a person gave one.
        let of_pool = match s.frame {
            Some(frame) => is_pool(&p, frame)?,
            None => false,
        };
        // A lane added later takes the structure's current margin, the frame's `User.visMargins`; a pool's lanes and a frame that holds none are as before.
        let current = match s.frame {
            Some(frame) if !of_pool => frame_reference_margin(&p, frame)?,
            _ => None,
        };
        let label = if of_pool && label == LANE_LABEL { POOL_LANE_LABEL } else { label };
        let dir = direction(&p, s.lanes)?.ok_or_else(|| not_part(s.lanes))?;
        // In a flowchart that runs from right to left the lanes' labels are at the right, and a lane at the end of standing lanes is at the left.
        let backwards = right_to_left(&p, &s, dir)?;
        let usual = if backwards { mirrored_side(lane_side(dir)) } else { lane_side(dir) };
        let order = p.list_members_of(s.lanes)?;
        if order.len() >= MAX_NEW {
            return Err(Problem::failed(format!("a swimlane list holds at most {MAX_NEW} lanes")));
        }
        let at_lane = target.and_then(|t| order.iter().position(|l| *l == t));
        let index = match (at_lane, place) {
            (Some(i), Place::Before) => i,
            (Some(i), Place::After) => i + 1,
            (None, _) => order.len(),
        };
        let reference = order.get(index.saturating_sub(1)).or_else(|| order.first()).copied();
        let list_box = p.bounds(s.lanes)?.map(Screen::of).ok_or_else(|| Problem::failed("the list of lanes has no box"))?;
        let (thick, side, strip) = match reference {
            Some(r) => {
                let b = p.bounds(r)?.map(Screen::of).ok_or_else(|| Problem::failed(format!("lane {r} has no box")))?;
                // The new lane's strip is the lane's beside it; its margin is the structure's current one, else a new lane's, by the drawing's units.
                let beside = Settings::read(&p, r)?;
                let strip = beside.style.is_some().then_some(beside.band);
                (b.main(dir), side_beside(&p, r, usual)?, strip)
            }
            None => (DEFAULT_THICKNESS_INCHES * p.k, usual, None),
        };
        let thick = thick.max(MIN_INCHES * p.k);
        let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
        if count >= MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let new = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        // At the end of the list for now: the layout puts it in its place and the lanes after it make room.
        let b = match dir {
            Dir::Down => Screen { l: list_box.l, t: list_box.b, r: list_box.r, b: list_box.b + thick },
            Dir::Across if backwards => Screen { l: list_box.l - thick, t: list_box.t, r: list_box.l, b: list_box.b },
            Dir::Across => Screen { l: list_box.r, t: list_box.t, r: list_box.r + thick, b: list_box.b },
        };
        let shape = if of_pool {
            pool_lane_shape(&part(new, b, side, (BAND_INCHES * p.k, LANE_MARGIN_INCHES * p.k, p.k), label), s.lanes)
        } else {
            let (fallback, round) = lane_measures(p.k, units);
            let round = current.unwrap_or(round);
            lane_shape(&part(new, b, side, (strip.unwrap_or(fallback), round, p.k), label), s.lanes)
        };
        let at = after_all(&p, &order, s.lanes);
        (s, index, new, (at, shape), s.lanes, strip)
    };
    let (place_at, shape) = at;
    insert_at(doc, page, place_at, shape)?;
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        graph.list_put(&p, list_id, new, Some(index))?;
        graph
    };
    graph.write(doc, page)?;
    relayout(doc, page, &s, Trigger::Lanes, Anchor::List)?;
    // A lane of a styled structure takes its look, with the strip it took from the lane beside it.
    super::swimlane_style::follow(doc, page, new, strip)?;
    Ok(Inserted { id: new, list: list_id, index, made: None })
}

/// Moves a lane (or a phase) to the place `to` of its list, from 0 (`swimlane.move`): it takes what it holds, and the others make room.
pub fn move_to(doc: &mut Document, page: u32, id: u32, to: usize) -> Result<usize, Problem> {
    let (s, list, order) = {
        let p = Page::read(doc, page)?;
        if !p.has(id) {
            return Err(Problem::bad(format!("page {page} has no shape {id}")));
        }
        let kind = role(&p, id)?;
        if !matches!(kind, Role::Lane | Role::Phase) {
            return Err(Problem::bad(format!("shape {id} is not a lane or a phase of a cross-functional flowchart")));
        }
        let s = structure_of(&p, id)?.ok_or_else(|| not_part(id))?;
        let list = p.list_of(id)?.ok_or_else(|| not_part(id))?;
        let mut order = p.list_members_of(list)?;
        let from = order.iter().position(|m| *m == id).ok_or_else(|| not_part(id))?;
        order.remove(from);
        let to = to.min(order.len());
        order.insert(to, id);
        (s, list, order)
    };
    let index = order.iter().position(|m| *m == id).unwrap_or(0);
    set_order(doc, page, list, &order)?;
    relayout(doc, page, &s, Trigger::Lanes, Anchor::List)?;
    Ok(index)
}

/// Resizes a lane's thickness, a phase's width or the length of the lanes (`swimlane.resize`), and lays the structure out again. A phase made wider takes the room from the next one; the lanes'
/// length is not changed by it. → whether anything changed.
pub fn resize(doc: &mut Document, page: u32, id: u32, sizes: Sizes) -> Result<bool, Problem> {
    let before = doc.clone();
    let (s, kind, to_write) = {
        let p = Page::read(doc, page)?;
        if !p.has(id) {
            return Err(Problem::bad(format!("page {page} has no shape {id}")));
        }
        let s = structure_for(&p, Some(id))?;
        let kind = role(&p, id)?;
        let dir = direction(&p, s.lanes)?.ok_or_else(|| not_part(s.lanes))?;
        let backwards = right_to_left(&p, &s, dir)?;
        let least = MIN_INCHES * p.k;
        let mut to_write: Option<Rect> = None;
        if let Some(size) = sizes.size {
            let size = checked("size", size)?;
            if size < least {
                return Err(least_words("`size`"));
            }
            let now = p.bounds(id)?.map(Screen::of).ok_or_else(|| Problem::failed(format!("shape {id} has no box")))?;
            // A width is measured from the edge the flowchart starts at: the left, or the right of one that runs from right to left.
            let wide = if backwards { Screen { l: now.r - size, ..now } } else { Screen { r: now.l + size, ..now } };
            let to = match (kind, dir) {
                (Role::Lane, Dir::Down) => Screen { b: now.t + size, ..now },
                (Role::Lane, Dir::Across) | (Role::Phase, Dir::Down) => wide,
                (Role::Phase, Dir::Across) => Screen { b: now.t + size, ..now },
                _ => {
                    return Err(Problem::bad(format!(
                        "`size` is for a lane (its thickness) or a phase (its width), and shape {id} is neither: `length` sets the length of the lanes"
                    )));
                }
            };
            to_write = Some(to.rect());
        }
        if let Some(length) = sizes.length {
            let length = checked("length", length)?;
            if length < least {
                return Err(least_words("`length`"));
            }
        }
        (s, kind, to_write)
    };
    if let Some(rect) = to_write {
        write_box(doc, page, id, rect)?;
    }
    let trigger = match (sizes.length, kind) {
        (Some(length), _) => Trigger::Length(length),
        (None, Role::Phase) => Trigger::Phase(id),
        (None, _) => Trigger::Lanes,
    };
    relayout(doc, page, &s, trigger, Anchor::List)?;
    Ok(*doc != before)
}

/// A shape's side of the heading as `container.heading` has it.
fn heading_of(p: &Page<'_>, id: u32) -> Result<Side, Problem> {
    Ok(Settings::read(p, id)?.heading)
}

/// The side the label of a new lane or phase put beside `id` is on: the side of `id`'s own label when DiaCraft drew it, and `fresh` beside a lane or a phase of a file, whose label is drawn
/// by its own cells.
fn side_beside(p: &Page<'_>, id: u32, fresh: Side) -> Result<Side, Problem> {
    let settings = Settings::read(p, id)?;
    Ok(if settings.style.is_some() { settings.heading } else { fresh })
}

fn swapped(side: Side) -> Side {
    match side {
        Side::Left => Side::Top,
        Side::Top => Side::Left,
        Side::Right => Side::Bottom,
        Side::Bottom => Side::Right,
    }
}

/// Puts the heading of each lane (or phase) of `groups` on the side given, one command for the lanes that share a side.
fn set_sides(doc: &mut Document, page: u32, groups: Vec<(Side, Vec<u32>)>) -> Result<(), Problem> {
    for (side, ids) in groups {
        if !ids.is_empty() {
            super::set_heading(doc, page, &ids, Some(side))?;
        }
    }
    Ok(())
}

/// Groups shapes by the side each is to have.
fn by_side(wanted: Vec<(u32, Side)>) -> Vec<(Side, Vec<u32>)> {
    let mut groups: Vec<(Side, Vec<u32>)> = Vec::new();
    for (id, side) in wanted {
        match groups.iter_mut().find(|(s, _)| *s == side) {
            Some((_, ids)) => ids.push(id),
            None => groups.push((side, vec![id])),
        }
    }
    groups
}

/// The side a lane's label is on at the start of its lane: the right of one in a flowchart that runs from right to left, else the left. Read once for each list of lanes (`known`).
fn label_start(p: &Page<'_>, lane: u32, known: &mut HashMap<u32, Side>) -> Result<Side, Problem> {
    let Some(list) = p.list_of(lane)? else { return Ok(Side::Left) };
    if let Some(side) = known.get(&list) {
        return Ok(*side);
    }
    let mut side = Side::Left;
    if let Some(s) = structure_of(p, lane)?
        && let Some(dir) = direction(p, s.lanes)?
        && right_to_left(p, &s, dir)?
    {
        side = Side::Right;
    }
    known.insert(list, side);
    Ok(side)
}

/// Rotate Lane Label (`swimlane.rotate_label`): the label of each lane named (a frame or a list names all its lanes) moves its strip to the other of left and top, so that the text turns a
/// quarter. The text stays. → the lanes whose label turned.
pub fn rotate_label(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let (wanted, lanes) = {
        let p = Page::read(doc, page)?;
        let mut lanes = Unique::new();
        for id in ids {
            if !p.has(*id) {
                return Err(Problem::bad(format!("page {page} has no shape {id}")));
            }
            match role(&p, *id)? {
                Role::Lane => {
                    lanes.push(*id);
                }
                Role::Frame | Role::Lanes => {
                    let s = structure_of(&p, *id)?.ok_or_else(|| not_part(*id))?;
                    let named = p.list_members_of(s.lanes)?;
                    // Each lane's label is restyled: a list of more lanes than a list is laid out with is not turned at once.
                    if named.len() > MAX_LIST_MEMBERS {
                        return Err(Problem::failed(format!(
                            "the list {} holds {} lanes, more than the {MAX_LIST_MEMBERS} whose labels are turned at once: name fewer lanes",
                            s.lanes,
                            named.len()
                        )));
                    }
                    for lane in named {
                        lanes.push(lane);
                    }
                }
                _ => return Err(Problem::bad(format!("shape {id} is not a lane, and has no lane label to rotate"))),
            }
        }
        let lanes = lanes.into_vec();
        let mut wanted: Vec<(u32, Side)> = Vec::with_capacity(lanes.len());
        // The side at the start of the lane for each list of lanes: the left, or the right of a flowchart that runs from right to left.
        let mut starts: HashMap<u32, Side> = HashMap::new();
        for lane in &lanes {
            let side = heading_of(&p, *lane)?;
            let start = label_start(&p, *lane, &mut starts)?;
            wanted.push((*lane, if side == start { Side::Top } else { start }));
        }
        (wanted, layers::unlocked(doc, page, lanes)?)
    };
    set_sides(doc, page, by_side(wanted))?;
    Ok(lanes)
}

/// Swimlane orientation (`swimlane.orientation`): the structure that `id` is a part of is turned over its diagonal about its top left corner. → whether it changed.
/// One that runs from right to left is turned as one that runs left to right, and runs from right to left again after.
pub fn set_orientation(doc: &mut Document, page: u32, id: u32, want: Dir) -> Result<bool, Problem> {
    let backwards = {
        let p = Page::read(doc, page)?;
        let s = structure_for(&p, Some(id))?;
        let dir = direction(&p, s.lanes)?.ok_or_else(|| not_part(s.lanes))?;
        dir != want && right_to_left(&p, &s, dir)?
    };
    if !backwards {
        return turn_over(doc, page, id, want);
    }
    super::swimlane_direction::mirror(doc, page, Some(id), false)?;
    let turned = turn_over(doc, page, id, want)?;
    super::swimlane_direction::mirror(doc, page, Some(id), true)?;
    Ok(turned)
}

/// The turn of [`set_orientation`], of a structure that runs from left to right.
fn turn_over(doc: &mut Document, page: u32, id: u32, want: Dir) -> Result<bool, Problem> {
    let before = doc.clone();
    let turn = {
        let p = Page::read(doc, page)?;
        let Some(frame) = turn_phases::plan_frame(&p, id, want)? else { return Ok(false) };
        turn_phases::plan_changes(&p, &frame, want)?
    };
    turn_phases::write_moves(doc, page, &turn)?;
    turn_phases::write_turned(doc, page, turn, &before)
}

/// A separator (`swimlane.insert_phase`): a phase is split in two. `target` is the phase (the last one when none), `place` says whether the new phase is the second part (`After`) or the first
/// (`Before`), and `at` is where it is split, a coordinate of the page in drawing units along the lanes (the middle when none). A structure with no phases is given a list of two.
pub fn insert_phase(
    doc: &mut Document,
    page: u32,
    target: Option<u32>,
    place: Place,
    at: Option<f64>,
    label: &str,
    above: u32,
) -> Result<Inserted, Problem> {
    require_page(doc, page)?;
    super::super::text_edit::check_text(label)?;
    let s = {
        let p = Page::read(doc, page)?;
        structure_for(&p, target)?
    };
    if s.phases.is_none() {
        return first_phases(doc, page, &s, label, above);
    }
    let req = phase_split::SplitRequest { target, place, at, label, above };
    let split = phase_split::plan_split(doc, page, &s, &req)?;
    let (new, list_id, index) = phase_split::write_split(doc, page, split)?;
    relayout(doc, page, &s, Trigger::Lanes, Anchor::List)?;
    Ok(Inserted { id: new, list: list_id, index, made: None })
}

/// The first separator of a structure with no phases: a list of two phases that share the length.
fn first_phases(doc: &mut Document, page: u32, s: &Structure, label: &str, above: u32) -> Result<Inserted, Problem> {
    let frame = phase_split::unlocked_frame(doc, page, s)?;
    let (dir, backwards, lanes_box, k, highest, count, behind) = {
        let p = Page::read(doc, page)?;
        let dir = direction(&p, s.lanes)?.ok_or_else(|| not_part(s.lanes))?;
        let backwards = right_to_left(&p, s, dir)?;
        let lanes_box = p.bounds(s.lanes)?.map(Screen::of).ok_or_else(|| Problem::failed("the list of lanes has no box"))?;
        let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
        // The new lists go in front of the list of lanes, whose fill is the inside of a styled structure, and behind the lanes.
        (dir, backwards, lanes_box, p.k, highest, count, p.at(s.lanes).or_else(|| p.at(frame)).unwrap_or(0))
    };
    if count.saturating_add(3) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let base = highest.max(above);
    let ids: Vec<u32> =
        (1..=3_u32).map(|n| base.checked_add(n).ok_or_else(|| Problem::failed("no shape ids are left on the page"))).collect::<Result<_, _>>()?;
    let (list_id, first, second) = (ids[0], ids[1], ids[2]);
    let band = PHASE_BAND_INCHES * k;
    let strip = BAND_INCHES * k;
    let whole = lanes_box.cross(dir);
    let (boxes, band_box) = band_boxes(dir, lanes_box, band, &[whole / 2.0, whole / 2.0]);
    let mut list_ties = Ties::default();
    list_ties.add(IN_CONTAINER, frame);
    list_ties.add(LIST_MEMBERS, first);
    list_ties.add(LIST_MEMBERS, second);
    let mut list = list_shape(
        &part(list_id, band_box.unwrap_or(lanes_box), Side::Top, (BAND_INCHES * k, 0.0, k), ""),
        crate::stencil::swimlane::PHASES,
        dir.turned().number(),
    );
    set_ties(&mut list, &list_ties);
    // Phases that run across a flowchart from right to left say so; the phases of standing lanes have their labels at the right.
    if backwards && dir == Dir::Down {
        run_right_to_left(&mut list);
    }
    let usual = if backwards { mirrored_side(phase_side(dir)) } else { phase_side(dir) };
    let mut made = vec![list];
    for (id, b) in [first, second].iter().zip(&boxes) {
        let mut ties = Ties::default();
        ties.add(IN_LIST, list_id);
        let mut phase = phase_shape(&part(*id, *b, usual, (strip, 0.0, k), label));
        set_ties(&mut phase, &ties);
        made.push(phase);
    }
    for (n, shape) in made.into_iter().enumerate() {
        insert_at(doc, page, behind + 1 + n, shape)?;
    }
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        graph.join(&p, frame, list_id, None)?;
        graph
    };
    graph.write(doc, page)?;
    let again = {
        let p = Page::read(doc, page)?;
        structure_of(&p, list_id)?.ok_or_else(|| Problem::failed("the list of phases was not found after it was made"))?
    };
    relayout(doc, page, &again, Trigger::Lanes, Anchor::List)?;
    // The list of phases of a styled structure takes the inside's fill.
    super::swimlane_style::follow(doc, page, list_id, None)?;
    Ok(Inserted {
        id: first,
        list: list_id,
        index: 0,
        made: Some(Created { frame, lane_list: s.lanes, lanes: Vec::new(), phase_list: Some(list_id), phases: vec![first, second] }),
    })
}

/// A box in paper inches: left, bottom, right, top.
fn inches(p: &Page<'_>, r: Rect) -> [f64; 4] {
    let k = if p.k > 0.0 { p.k } else { 1.0 };
    [r.x0 / k, r.y0 / k, r.x1 / k, r.y1 / k]
}

/// The first [`MAX_LABEL_CHARS`] characters of the shape's text, read from the shape itself (a search of the page for each of many lanes would cost their product, and a text of a hundred
/// thousand characters is not copied for each). **A step of the command's budget for the label and for each part of its text that is walked**, whatever the part is, charged before the part
/// is looked at; the walk ends at [`MAX_LABEL_PARTS`] parts, or when the characters are enough, before the next part of any kind is visited.
pub(super) fn label_of(p: &Page<'_>, id: u32) -> Result<String, Problem> {
    p.work.charge(4)?;
    let Some(at) = p.shape_ref(id) else { return Ok(String::new()) };
    let Some(shape) = p.doc.shape(&at) else { return Ok(String::new()) };
    let mut out = String::new();
    let mut left = MAX_LABEL_CHARS;
    for part in shape.text.iter().flat_map(|t| t.parts.iter()).take(MAX_LABEL_PARTS) {
        if left == 0 {
            break;
        }
        p.work.charge(1)?;
        if let diacraft_doc::TextPart::Chars(chars) = part {
            let before = out.len();
            out.extend(chars.chars().take(left));
            left = left.saturating_sub(out[before..].chars().count());
        }
    }
    Ok(out)
}

/// What `swimlane.info` tells of each of the lanes or phases `ids`, which lie along `along`; `fresh` is the side of the label of one another program drew (its own cells draw it).
fn info_of(p: &Page<'_>, ids: &[u32], along: Dir, fresh: Side) -> Result<Vec<PartInfo>, Problem> {
    let mut out = Vec::with_capacity(ids.len().min(MAX_LIST_MEMBERS));
    for id in ids.iter().take(MAX_LIST_MEMBERS) {
        let bounds = p.bounds(*id)?;
        let size = bounds.map_or(0.0, |r| Screen::of(r).main(along));
        let text = label_of(p, *id)?;
        out.push(PartInfo {
            id: *id,
            size: if p.k > 0.0 { size / p.k } else { size },
            heading: side_beside(p, *id, fresh)?,
            text,
            rect: bounds.map(|r| inches(p, r)),
        });
    }
    Ok(out)
}

/// The structures of a page, each once (a query).
pub fn describe(doc: &Document, page: u32) -> Result<Vec<StructureInfo>, Problem> {
    let p = Page::read(doc, page)?;
    let mut out: Vec<StructureInfo> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for id in &p.containers {
        if role(&p, *id)? != Role::Lanes || !seen.insert(*id) {
            continue;
        }
        let Some(dir) = direction(&p, *id)? else { continue };
        let Some(s) = structure_of(&p, *id)? else { continue };
        let backwards = right_to_left(&p, &s, dir)?;
        let side_of = |side: Side| if backwards { mirrored_side(side) } else { side };
        let lanes = p.list_members_of(s.lanes)?;
        let phases = match s.phases {
            Some(list) => p.list_members_of(list)?,
            None => Vec::new(),
        };
        let length = match p.bounds(s.lanes)?.map(Screen::of) {
            Some(b) if p.k > 0.0 => b.cross(dir) / p.k,
            Some(b) => b.cross(dir),
            None => 0.0,
        };
        let whole = match s.frame {
            Some(frame) => p.bounds(frame)?,
            None => p.bounds(s.lanes)?,
        };
        let pool = match s.frame {
            Some(frame) => is_pool(&p, frame)?,
            None => false,
        };
        // The structure's margin, in paper inches: the frame's Settings margin, which reads the reference cell the Margins menu marks.
        let margin = match s.frame {
            Some(frame) => {
                let held = Settings::read(&p, frame)?.margin;
                if p.k > 0.0 { held / p.k } else { held }
            }
            None => 0.0,
        };
        let style = match s.frame {
            Some(frame) if !pool => super::swimlane_style::style_of(&p, frame)?.map(|st| st.id),
            _ => None,
        };
        out.push(StructureInfo {
            pool,
            frame: s.frame,
            lane_list: s.lanes,
            phase_list: s.phases,
            dir,
            right_to_left: backwards,
            length,
            margin,
            rect: whole.map(|r| inches(&p, r)),
            lanes: info_of(&p, &lanes, dir, side_of(lane_side(dir)))?,
            phases: info_of(&p, &phases, dir.turned(), side_of(phase_side(dir)))?,
            style,
        });
    }
    Ok(out)
}

/// The structure that each of the shapes `ids` is a part of, as (the shape, the role word, the lane list) for the shapes that are parts: what the window asks, to know what is selected.
pub fn roles_of(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, &'static str, u32)>, Problem> {
    let p = Page::read(doc, page)?;
    let mut out = Vec::new();
    for id in ids {
        let word = match role(&p, *id)? {
            Role::Frame => "frame",
            Role::Lanes => "lanes",
            Role::Phases => "phases",
            Role::Lane => "lane",
            Role::Phase => "phase",
            Role::Other => continue,
        };
        if let Some(s) = structure_of(&p, *id)? {
            out.push((*id, word, s.lanes));
        }
    }
    Ok(out)
}
