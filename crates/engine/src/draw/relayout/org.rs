//! The organization chart: positions, the links between them, and the layout of a chart (`docs/commands/diagrams.md` "The Organization Chart").
//! The specifications give it in sentences, not
//! cells: every rule here is ours unless it names a source. A
//! position is a shape at the top of a page that holds the marker `User.DiaCraftOrgPosition`, the reference's own pair (its kind by [`kind_of_code`])
//! or Compact's category, all read only; a member never is one (`org_group.rs`). The hierarchy is the glue: [`link`] gives a position one manager and
//! refuses a reporting loop in words, and [`dropped`] links a position dropped inside the box of another. `diacraft_layout::org_chart` lays the chart
//! out as a tree, by the page's `PlaceStyle` ([`ChartLayout`]) and each manager's own `ShapePlaceStyle`. A page is read once, within
//! [`MAX_PAGE_SHAPES`] and [`MAX_GLUE_ROWS`], a chart over [`MAX_NODES`] positions is refused in words, and every lookup is by a map.

mod arrangement;
mod chart;
mod codes;

pub use chart::Chart;
pub use codes::kind_of_code;

use self::codes::code_of;
pub(crate) use arrangement::{ARRANGEMENTS, Arrangement};
use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, CellEdit, Document, Lookup, Owner, Resolver, RowKey, Shape, ShapeRef, ShapeType, SheetRef, Value as CellValue};
use diacraft_layout::{Align, Direction, OrgSettings, Side, Spread, Style, Work, org_chart_with};

use super::super::route::Dir;
use super::scope::{self, MAX_GLUE_ROWS, MAX_NODES, MAX_PAGE_SHAPES, Scope};
use super::{Current, Done, Request, Routing, current, relayout};
use crate::draw::read::Reader;
use crate::draw::{End, Problem, add_connector_above, delete_shapes, move_shapes, write_cells};
use crate::stencil::orgchart::MARKER_ROW;

/// The longest the kind of a position is read as, in characters.
const MAX_KIND_CHARS: usize = 64;

// ---- the reference's own positions ((2) and (3)) ------------------------------------------------------------------

/// The user row of the reference's positions that names their class, and the class of an org chart's.
const REPLACE_CLASS_ROW: &str = "msvReplaceClass";
const REPLACE_CLASS: &str = "visOrgChart";
/// The user row that holds the code of the kind of a reference position.
const SHAPE_TYPE_ROW: &str = "ShapeType";
/// The user row of the reference's Compact cards, and its value.
const CATEGORIES_ROW: &str = "msvShapeCategories";
const CATEGORY: &str = "OrgChart";

/// The kinds the reference's `User.ShapeType` codes 0 to 6 name (the same seven in every family with data).
pub const REFERENCE_KINDS: [&str; 7] = ["Executive", "Manager", "Position", "Consultant", "Vacancy", "Assistant", "Staff"];

/// The layouts, in the order of the gallery.
pub(crate) const LAYOUTS: [ChartLayout; 6] = [
    ChartLayout::TopToBottom,
    ChartLayout::BottomToTop,
    ChartLayout::LeftToRight,
    ChartLayout::RightToLeft,
    ChartLayout::HangingRight,
    ChartLayout::HangingLeft,
];

/// A position of an org chart: a shape at the top of a page that holds the marker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub id: u32,
    pub at: ShapeRef,
    /// The kind of position: `Executive`, `Manager`, `Position`, `Assistant`, `Consultant`, `Vacancy` for the stencil's, anything a file holds.
    pub kind: String,
}

/// A connector that makes `manager` the manager of `report`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub connector: u32,
    pub manager: u32,
    pub report: u32,
}

// ---- the layouts ------------------------------------------------------------------------------------------------------

/// The six layouts of the Org Chart tab's gallery for a whole chart: the four directions, each with the reports of a manager side by side, and the two that hang them
/// in a column. The specifications say a Layout choice "rearranges the chart's hierarchy into another pattern" and do not list the patterns: these are ours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartLayout {
    TopToBottom,
    BottomToTop,
    LeftToRight,
    RightToLeft,
    HangingRight,
    HangingLeft,
}

/// How an org chart of a scope is laid out: the flow, and how each shape of the scope (by its place in the scope) sets out its reports.
pub(super) struct Plan {
    flow: Direction,
    spreads: Vec<Spread>,
}

/// What a call lays out and how.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ChartRequest {
    /// A layout for the whole chart (clearing every manager's own choice), or `None` to keep what the page and its managers say.
    pub layout: Option<ChartLayout>,
    /// The spaces along x and along y in drawing units, or `None` for the page's.
    pub spacing: Option<(f64, f64)>,
}

/// What laying a chart out did.
#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    /// How many positions the chart has, and the layout's own account.
    pub positions: usize,
    pub done: Done,
    /// Whether the chart's choices (the page's and the managers') were written, apart from the move.
    pub changed: bool,
}

// ---- links ------------------------------------------------------------------------------------------------------------

/// What [`link`] did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linked {
    /// The connector that joins the manager to the report, new or the one that was there.
    pub connector: u32,
    /// The connectors that linked the report to another manager and were taken away.
    pub replaced: Vec<u32>,
    /// Whether anything changed: false when the manager had the report already.
    pub changed: bool,
}

/// What a drop onto a position did.
#[derive(Clone, Debug, PartialEq)]
pub struct Dropped {
    pub manager: u32,
    pub linked: Linked,
    pub laid: Laid,
}

impl ChartLayout {
    /// The word a command spells it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            ChartLayout::TopToBottom => "top_to_bottom",
            ChartLayout::BottomToTop => "bottom_to_top",
            ChartLayout::LeftToRight => "left_to_right",
            ChartLayout::RightToLeft => "right_to_left",
            ChartLayout::HangingRight => "hanging_right",
            ChartLayout::HangingLeft => "hanging_left",
        }
    }

    /// The layout a word names.
    pub(crate) fn parse(word: &str) -> Option<ChartLayout> {
        LAYOUTS.into_iter().find(|l| l.name() == word)
    }

    /// The `PlaceStyle` the page holds for it.
    fn style(self) -> Style {
        match self {
            ChartLayout::TopToBottom => Style::Hierarchy(Direction::TopToBottom, Align::Center),
            ChartLayout::BottomToTop => Style::Hierarchy(Direction::BottomToTop, Align::Center),
            ChartLayout::LeftToRight => Style::Hierarchy(Direction::LeftToRight, Align::Center),
            ChartLayout::RightToLeft => Style::Hierarchy(Direction::RightToLeft, Align::Center),
            ChartLayout::HangingRight => Style::CompactTree { run: Side::Down, level: Side::Right },
            ChartLayout::HangingLeft => Style::CompactTree { run: Side::Down, level: Side::Left },
        }
    }

    /// The layout a page's `PlaceStyle` stands for, when it is one of the six (a hierarchy of any alignment counts for its direction).
    pub(crate) fn of_style(style: Style) -> Option<ChartLayout> {
        match style {
            Style::Hierarchy(Direction::TopToBottom, _) => Some(ChartLayout::TopToBottom),
            Style::Hierarchy(Direction::BottomToTop, _) => Some(ChartLayout::BottomToTop),
            Style::Hierarchy(Direction::LeftToRight, _) => Some(ChartLayout::LeftToRight),
            Style::Hierarchy(Direction::RightToLeft, _) => Some(ChartLayout::RightToLeft),
            Style::CompactTree { run: Side::Down, level: Side::Right } => Some(ChartLayout::HangingRight),
            Style::CompactTree { run: Side::Down, level: Side::Left } => Some(ChartLayout::HangingLeft),
            _ => None,
        }
    }
}

/// The marker's address.
fn marker() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(MARKER_ROW), "Value")
}

/// The marker a shape holds of its own, as the kind it names.
fn own_kind(shape: &diacraft_doc::Shape) -> Option<String> {
    match shape.sheet.lookup(&marker()) {
        Lookup::Found(cell) => {
            let text = cell.value.as_ref()?.text().trim();
            (!text.is_empty()).then(|| text.chars().take(MAX_KIND_CHARS).collect())
        }
        _ => None,
    }
}

/// The kind each master of the document names: the marker its first shape holds.
fn master_kinds(doc: &Document) -> HashMap<u32, String> {
    doc.masters.iter().filter_map(|m| Some((m.id, own_kind(m.shapes.get(0)?)?))).collect()
}

/// The value a shape holds in the user row `row`, of its own or by inheritance (its master, a style).
fn user_value<'a>(resolver: &Resolver<'a>, sheet: &SheetRef, row: &str) -> Option<&'a CellValue> {
    resolver.resolve(sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))?.value.cell?.value.as_ref()
}

/// Whether a value is `word`, blanks around it and the case of its letters aside.
fn is_word(value: &CellValue, word: &str) -> bool {
    value.text().trim().eq_ignore_ascii_case(word)
}

/// The kind of a shape at the top of a page that holds no marker by the reference's own rows ((2) and (3)): the pair `User.msvReplaceClass` "visOrgChart" and
/// `User.ShapeType` a whole number gives the kind its code names; a group holding `User.msvShapeCategories` "OrgChart" (Compact's card) is a `Position`. `None` for anything else.
fn reference_kind(resolver: &Resolver<'_>, shape: &Shape, at: &ShapeRef) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    if user_value(resolver, &sheet, REPLACE_CLASS_ROW).is_some_and(|v| is_word(v, REPLACE_CLASS))
        && let Some(code) = user_value(resolver, &sheet, SHAPE_TYPE_ROW).and_then(CellValue::number).filter(|n| n.fract() == 0.0)
    {
        return Some(kind_of_code(code).to_owned());
    }
    (shape.kind == ShapeType::Group && user_value(resolver, &sheet, CATEGORIES_ROW).is_some_and(|v| is_word(v, CATEGORY)))
        .then(|| String::from("Position"))
}

/// The kind of position the shape `at` is, when it is one: a shape at the top of a page, not a guide, that holds the marker (of its own, or through its master's
/// first shape as [`positions`] reads it) or the reference's own rows. `None` for a member, whatever it holds.
pub(crate) fn kind_at(doc: &Document, shape: &Shape, at: &ShapeRef) -> Option<String> {
    if at.path.len() != 1 || shape.kind == ShapeType::Guide {
        return None;
    }
    own_kind(shape)
        .or_else(|| {
            // The last master with this `ID` that holds the marker, as `master_kinds`' map has it.
            let id = shape.master?;
            doc.masters.iter().rev().filter(|m| m.id == id).find_map(|m| own_kind(m.shapes.get(0)?))
        })
        .or_else(|| reference_kind(&Resolver::new(doc), shape, at))
}

/// The positions at the top of a page, in the page's order. A page with more than [`MAX_PAGE_SHAPES`] shapes at its top is refused in words, before any is read.
pub fn positions(doc: &Document, page: u32) -> Result<Vec<Position>, Problem> {
    crate::tally::draw::position_read();
    let p = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if p.shapes.len() > MAX_PAGE_SHAPES {
        return Err(Problem::failed(format!(
            "the page has {} shapes at its top, more than the {MAX_PAGE_SHAPES} the org chart reads: split the drawing over pages",
            p.shapes.len()
        )));
    }
    let masters = master_kinds(doc);
    let resolver = Resolver::new(doc);
    let mut out = Vec::new();
    for (i, shape) in p.shapes.iter().enumerate() {
        if shape.kind == ShapeType::Guide {
            continue;
        }
        let at = ShapeRef { owner: Owner::Page(page), path: vec![u32::try_from(i).unwrap_or(u32::MAX)] };
        let kind = own_kind(shape).or_else(|| shape.master.and_then(|m| masters.get(&m).cloned())).or_else(|| reference_kind(&resolver, shape, &at));
        if let Some(kind) = kind {
            out.push(Position { id: shape.id, at, kind });
        }
    }
    Ok(out)
}

/// How many positions each page of the document holds, and the total, stopping at the first page past `limit` shapes read in all: `(pages with positions, total, complete)`. What the
/// window asks to know whether the drawing has an org chart (the Org Chart tab). With `quick` it stops at the first page that holds a position (the totals are then that page's, and the
/// answer is not `complete`): the tab needs to know there is a chart and no more.
pub fn summary(doc: &Document, limit: usize, quick: bool) -> (Vec<(u32, usize)>, usize, bool) {
    let masters = master_kinds(doc);
    let resolver = Resolver::new(doc);
    let (mut pages, mut total, mut read) = (Vec::new(), 0_usize, 0_usize);
    for p in doc.pages.iter() {
        let mut here = 0_usize;
        for (i, shape) in p.shapes.iter().enumerate() {
            read += 1;
            if read > limit {
                return (pages, total, false);
            }
            if shape.kind != ShapeType::Guide
                && (own_kind(shape).is_some()
                    || shape.master.is_some_and(|m| masters.contains_key(&m))
                    || reference_kind(&resolver, shape, &ShapeRef::top(Owner::Page(p.id), u32::try_from(i).unwrap_or(u32::MAX))).is_some())
            {
                here += 1;
            }
        }
        if here > 0 {
            pages.push((p.id, here));
            total += here;
            if quick {
                return (pages, total, false);
            }
        }
    }
    (pages, total, true)
}

/// Reads the chart of a page: its positions and the connectors glued (begin and end) to two of them. A page with more glued ends than [`MAX_GLUE_ROWS`] is refused in words.
pub fn chart(doc: &Document, page: u32) -> Result<Chart, Problem> {
    let positions = positions(doc, page)?;
    let p = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if p.connects.len() > MAX_GLUE_ROWS {
        return Err(Problem::failed(format!(
            "the page has {} glued ends, more than the {MAX_GLUE_ROWS} the org chart reads: split the drawing over pages",
            p.connects.len()
        )));
    }
    let ids: HashSet<u32> = positions.iter().map(|p| p.id).collect();
    let mut links: Vec<Link> = scope::glue_ends(doc, page)
        .into_iter()
        .filter_map(|(connector, ends)| match ends {
            [Some(manager), Some(report)] if manager != report && ids.contains(&manager) && ids.contains(&report) => {
                Some(Link { connector, manager, report })
            }
            _ => None,
        })
        .collect();
    links.sort_unstable_by_key(|l| l.connector);
    let place: HashMap<u32, usize> = positions.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
    let (mut of_manager, mut of_report): (HashMap<u32, Vec<usize>>, HashMap<u32, Vec<usize>>) = (HashMap::new(), HashMap::new());
    for (i, l) in links.iter().enumerate() {
        of_manager.entry(l.manager).or_default().push(i);
        of_report.entry(l.report).or_default().push(i);
    }
    Ok(Chart { positions, links, place, of_manager, of_report })
}

/// The flow of a chart and how its managers set out their reports when their own cell says nothing, from the page's style. `None` for a style that is no hierarchy or compact tree.
fn flow_of(style: Style) -> Option<(Direction, Spread)> {
    match style {
        Style::Hierarchy(dir, _) => Some((dir, Spread::Across)),
        Style::CompactTree { run, level } => {
            let dir = match run {
                Side::Down => Direction::TopToBottom,
                Side::Up => Direction::BottomToTop,
                Side::Right => Direction::LeftToRight,
                Side::Left => Direction::RightToLeft,
            };
            Some((dir, spread_of_level(dir, level)))
        }
        _ => None,
    }
}

/// The side of a flow's across axis (right of a flow down or up the page, below a flow across it) a compact tree's `level` side is on.
fn spread_of_level(flow: Direction, level: Side) -> Spread {
    // The across axis of a flow, as a direction on the page, `y` up: x for a flow down or up, minus y for a flow across.
    let across = if matches!(flow, Direction::TopToBottom | Direction::BottomToTop) { (1.0, 0.0) } else { (0.0, -1.0) };
    let (lx, ly) = match level {
        Side::Right => (1.0, 0.0),
        Side::Left => (-1.0, 0.0),
        Side::Up => (0.0, 1.0),
        Side::Down => (0.0, -1.0),
    };
    if across.0 * lx + across.1 * ly < 0.0 { Spread::Before } else { Spread::After }
}

/// How a shape's `ShapePlaceStyle` code sets out its reports: the page's choice for 0 and 15, across for a hierarchy or a flowchart code, hanging for a compact tree.
fn spread_of_code(code: u8, flow: Direction, page: Spread) -> Spread {
    match code {
        0 | 15 => page,
        7..=14 => match super::style_of_code(code) {
            Style::CompactTree { level, .. } => spread_of_level(flow, level),
            _ => page,
        },
        _ => Spread::Across,
    }
}

/// The plan of a scope: the flow and the page's choice from `req.style`, each shape's own choice from its `ShapePlaceStyle`.
pub(super) fn plan(doc: &Document, scope: &Scope, req: &Request) -> Result<Plan, Problem> {
    let (flow, page) = flow_of(req.style).ok_or_else(|| Problem::bad("an org chart is laid out as a hierarchy or a compact tree"))?;
    let reader = Reader::new(doc);
    let spreads: Vec<Spread> = scope.nodes.iter().map(|n| spread_of_code(code_of(&reader, &n.at), flow, page)).collect();
    Ok(Plan { flow, spreads })
}

/// The sides a connector from the manager at place `manager` of the scope is glued at (ours): out of the manager along the flow and into the report from the side it
/// is set off, which is the top of a report under a manager that sets its reports side by side (a flow down the page), and the left side of a report in a column to the right of the
/// manager's middle line (the right side for one to the left of it). **The point is chosen by its place on the box** (`connectors::reglue_all`): the point at the middle of that side,
/// never by its row's number; of two points at one place (an org chart family's `Top` and `Float`) the first is taken, and a shape with no point there is glued by the way its points face.
pub(super) fn sides(plan: &Plan, manager: usize) -> (Dir, Dir) {
    let spread = plan.spreads.get(manager).copied().unwrap_or(Spread::Across);
    match (plan.flow, spread) {
        (Direction::TopToBottom, Spread::Across) => (Dir::Down, Dir::Up),
        (Direction::TopToBottom, Spread::After) => (Dir::Down, Dir::Left),
        (Direction::TopToBottom, Spread::Before) => (Dir::Down, Dir::Right),
        (Direction::BottomToTop, Spread::Across) => (Dir::Up, Dir::Down),
        (Direction::BottomToTop, Spread::After) => (Dir::Up, Dir::Left),
        (Direction::BottomToTop, Spread::Before) => (Dir::Up, Dir::Right),
        (Direction::LeftToRight, Spread::Across) => (Dir::Right, Dir::Left),
        (Direction::LeftToRight, Spread::After) => (Dir::Down, Dir::Left),
        (Direction::LeftToRight, Spread::Before) => (Dir::Up, Dir::Left),
        (Direction::RightToLeft, Spread::Across) => (Dir::Left, Dir::Right),
        (Direction::RightToLeft, Spread::After) => (Dir::Down, Dir::Right),
        (Direction::RightToLeft, Spread::Before) => (Dir::Up, Dir::Right),
    }
}

/// The places of the shapes of a scope laid out as an org chart by `plan`.
pub(super) fn places(graph: &diacraft_layout::Graph, plan: &Plan, req: &Request, work: &mut Work) -> Result<Vec<(f64, f64)>, Problem> {
    // The page's spaces are along x and along y, whichever way the flow runs: the layout turns them.
    let settings = OrgSettings { direction: plan.flow, spreads: &plan.spreads, gap_x: req.avenue.0, gap_y: req.avenue.1 };
    let mut places = org_chart_with(graph, &settings, work).map_err(|e| match e {
        diacraft_layout::Error::Invalid(words) => Problem::bad(words),
        diacraft_layout::Error::TooLarge(words) => Problem::failed(words),
    })?;
    keep_root_centres(graph, &mut places);
    Ok(places)
}

/// Observed: an org chart laid out again keeps **each root position's centre** where it was, and sets the rest about it. A root is a
/// position no link makes a report; a chart that is a ring has none and keeps the corner, as a diagram of another kind does. The chart is handled in its parts (the shapes
/// joined by a link, either way): a part is moved whole by the one place that keeps the middle of its roots where the page had them — a part with one root moves by that root's centre
/// exactly, and a part with several roots by the middle of those roots. `places` come from the layout, which kept the diagram's corner; the part is not laid out again.
fn keep_root_centres(graph: &diacraft_layout::Graph, places: &mut [(f64, f64)]) {
    let n = graph.nodes.len();
    if n == 0 || places.len() != n {
        return;
    }
    // The part of a shape: the shapes joined by a link are one part, the way the layout reads them.
    let mut part: Vec<usize> = (0..n).collect();
    fn part_of(part: &mut [usize], mut i: usize) -> usize {
        while part[i] != i {
            part[i] = part[part[i]];
            i = part[i];
        }
        i
    }
    let edge = |a: u32, b: u32| match (usize::try_from(a), usize::try_from(b)) {
        (Ok(a), Ok(b)) if a < n && b < n && a != b => Some((a, b)),
        _ => None,
    };
    for &(a, b) in &graph.edges {
        let Some((a, b)) = edge(a, b) else { continue };
        let (a, b) = (part_of(&mut part, a), part_of(&mut part, b));
        if a != b {
            part[a.max(b)] = a.min(b);
        }
    }
    // The roots: the shapes no link makes a report.
    let mut reported = vec![false; n];
    for &(a, b) in &graph.edges {
        if let Some((_, b)) = edge(a, b) {
            reported[b] = true;
        }
    }
    // What moving each part's roots back where they were asks, summed by part: a part with no root (a ring) is left at the layout's corner.
    let mut sums = vec![(0.0_f64, 0.0_f64, 0_u32); n];
    for (i, node) in graph.nodes.iter().enumerate() {
        if reported[i] {
            continue;
        }
        let (dx, dy) = (node.x - places[i].0, node.y - places[i].1);
        if !(dx.is_finite() && dy.is_finite()) {
            continue;
        }
        let p = part_of(&mut part, i);
        sums[p] = (sums[p].0 + dx, sums[p].1 + dy, sums[p].2 + 1);
    }
    for (i, place) in places.iter_mut().enumerate() {
        let (dx, dy, count) = sums[part_of(&mut part, i)];
        if count > 0 {
            let count = f64::from(count);
            *place = (place.0 + dx / count, place.1 + dy / count);
        }
    }
}

/// The page's own style when it is one an org chart is laid out in, else a hierarchy down the page.
fn page_style(now: &Current) -> Style {
    if flow_of(now.style).is_some() && now.place_style != 0 { now.style } else { ChartLayout::TopToBottom.style() }
}

/// Lays the chart of a page out. A page with no position is refused in words.
pub(crate) fn lay_out(doc: &mut Document, page: u32, req: &ChartRequest) -> Result<Laid, Problem> {
    let before = doc.clone();
    let ids: Vec<u32> = positions(doc, page)?.into_iter().map(|p| p.id).collect();
    if ids.is_empty() {
        return Err(Problem::bad("the page has no org chart: drop a position from the Organization Chart Shapes onto it"));
    }
    if ids.len() > MAX_NODES {
        return Err(Problem::failed(format!(
            "the chart has {} positions, more than the {MAX_NODES} a layout places at once: split the drawing over pages",
            ids.len()
        )));
    }
    if req.layout.is_some() {
        clear_arrangements(doc, page, &ids)?;
    }
    let now = current(doc, page)?;
    let style = req.layout.map_or_else(|| page_style(&now), ChartLayout::style);
    let avenue = req.spacing.unwrap_or(now.avenue);
    let request =
        Request { style, avenue, cells: Vec::new(), routing: Routing::Keep, resize_page: None, org: true, keep_glue: false, straight_bends: false };
    let done = relayout(doc, page, Some(&ids), &request)?;
    Ok(Laid { positions: ids.len(), changed: *doc != before, done })
}

/// Writes 0 to the `ShapePlaceStyle` of each position that holds another number: the page's choice is theirs again.
fn clear_arrangements(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let writes: Vec<(SheetRef, CellAddr, CellEdit)> = {
        let reader = Reader::new(doc);
        let found = crate::draw::scan::named(doc, page, ids)?.1;
        found
            .into_iter()
            .filter(|(_, at)| code_of(&reader, at) != 0)
            .map(|(_, at)| (SheetRef::Shape(at), CellAddr::direct("ShapePlaceStyle"), CellEdit::Value(CellValue::from_text("0"))))
            .collect()
    };
    if writes.is_empty() { Ok(()) } else { write_cells(doc, writes) }
}

/// Sets how the reports of position `id` are set out: its `ShapePlaceStyle`. → whether the cell changed. The layout is not run: [`lay_out`] does it.
pub(crate) fn arrange(doc: &mut Document, page: u32, id: u32, how: Arrangement) -> Result<bool, Problem> {
    let found = positions(doc, page)?.into_iter().find(|p| p.id == id).ok_or_else(|| not_a_position(page, id))?;
    let now = current(doc, page)?;
    let flow = flow_of(page_style(&now)).map_or(Direction::TopToBottom, |(d, _)| d);
    let want = how.code(flow);
    let have = {
        let reader = Reader::new(doc);
        code_of(&reader, &found.at)
    };
    if have == want {
        return Ok(false);
    }
    write_cells(
        doc,
        vec![(SheetRef::Shape(found.at), CellAddr::direct("ShapePlaceStyle"), CellEdit::Value(CellValue::from_text(&want.to_string())))],
    )?;
    Ok(true)
}

/// The arrangement a position holds (its `ShapePlaceStyle`, as [`Arrangement::of_code`] reads it).
pub(crate) fn arrangement_of(doc: &Document, at: &ShapeRef) -> Arrangement {
    Arrangement::of_code(code_of(&Reader::new(doc), at))
}

pub(super) fn not_a_position(page: u32, id: u32) -> Problem {
    Problem::bad(format!("shape {id} of page {page} is not a position of an org chart (a shape dropped from the Organization Chart Shapes)"))
}

/// Makes `manager` the manager of `report`: a connector from the one to the other, glued, and the report's old link, if it had one to another position, taken away. A position
/// that is the report itself, or reports (through any number of others) to the report, is refused in words: it would close a loop. The `ID` of the new connector is above `above`.
pub fn link(doc: &mut Document, page: u32, report: u32, manager: u32, above: u32) -> Result<Linked, Problem> {
    let chart = chart(doc, page)?;
    for id in [report, manager] {
        if chart.position(id).is_none() {
            return Err(not_a_position(page, id));
        }
    }
    if report == manager {
        return Err(Problem::bad(format!("position {report} cannot be its own manager")));
    }
    if let Some(same) = chart.managers_of(report).find(|l| l.manager == manager) {
        return Ok(Linked { connector: same.connector, replaced: Vec::new(), changed: false });
    }
    if reaches(&chart, report, manager) {
        return Err(Problem::bad(format!(
            "position {manager} reports to position {report}, directly or through others: making it {report}'s manager would close a reporting loop"
        )));
    }
    let replaced: Vec<u32> = chart.managers_of(report).map(|l| l.connector).collect();
    if !replaced.is_empty() {
        delete_shapes(doc, page, &replaced)?;
    }
    let made = add_connector_above(doc, page, &End::Shape { id: manager, point: None }, &End::Shape { id: report, point: None }, above)?;
    // The new report goes last among the manager's: it is set past the others in the layout's frame, where the layout reads the order from.
    let siblings: Vec<u32> = chart.reports_of(manager).filter(|l| l.report != report).map(|l| l.report).collect();
    if !siblings.is_empty() {
        let flow = flow_of(page_style(&current(doc, page)?)).map_or(Direction::TopToBottom, |(d, _)| d);
        set_last(doc, page, report, &siblings, flow)?;
    }
    Ok(Linked { connector: made.id, replaced, changed: true })
}

/// Whether `to` is among the reports of `from`, directly or through others: a walk down the links, each position once.
fn reaches(chart: &Chart, from: u32, to: u32) -> bool {
    let mut seen: HashSet<u32> = HashSet::from([from]);
    let mut stack = vec![from];
    while let Some(v) = stack.pop() {
        for l in chart.reports_of(v) {
            if l.report == to {
                return true;
            }
            if seen.insert(l.report) {
                stack.push(l.report);
            }
        }
    }
    false
}

/// The manager a drop at `at` (the page's drawing units) lands on: the position, other than `except`, whose box holds the point; the smallest box, and the later one in the page's order
/// where two are as small.
fn position_under(doc: &Document, positions: &[Position], at: (f64, f64), except: u32) -> Option<u32> {
    let reader = Reader::new(doc);
    let mut best: Option<(f64, u32)> = None;
    for p in positions.iter().filter(|p| p.id != except) {
        let corners = reader.corners(&p.at);
        if corners.iter().any(|(x, y)| !(x.is_finite() && y.is_finite())) {
            continue;
        }
        let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
        for (x, y) in corners {
            lo = (lo.0.min(x), lo.1.min(y));
            hi = (hi.0.max(x), hi.1.max(y));
        }
        if at.0 >= lo.0 && at.0 <= hi.0 && at.1 >= lo.1 && at.1 <= hi.1 {
            let area = (hi.0 - lo.0) * (hi.1 - lo.1);
            if best.is_none_or(|(a, _)| area <= a) {
                best = Some((area, p.id));
            }
        }
    }
    best.map(|(_, id)| id)
}

/// Whether the shape `id` just dropped on `page` is a position: the shape a drop makes is the last of the page's list, so it is looked at first and no walk of the page is made for a shape that
/// is no position (a drop on a page of 100,000 shapes costs this and no more).
fn is_new_position(doc: &Document, page: u32, id: u32) -> bool {
    let Some(p) = doc.page(page) else { return false };
    let Some(last) = p.shapes.len().checked_sub(1) else { return false };
    let Some(shape) = p.shapes.get(last).filter(|s| s.id == id) else { return false };
    own_kind(shape).is_some()
        || shape.master.is_some_and(|m| doc.masters.iter().any(|mm| mm.id == m && mm.shapes.get(0).is_some_and(|s| own_kind(s).is_some())))
        || (shape.kind != ShapeType::Guide
            && reference_kind(&Resolver::new(doc), shape, &ShapeRef::top(Owner::Page(page), u32::try_from(last).unwrap_or(u32::MAX))).is_some())
}

/// [`dropped`] for the command that drops a shape, which **never fails for it**: a position that cannot be linked (a page past what the chart reads, a chart past what a layout places) is
/// left where it was dropped and the words say why. The drop's own document is changed only when the whole link and layout were made. → what was done, and the words if the drop was left alone.
pub fn on_drop(doc: &mut Document, page: u32, id: u32, at: (f64, f64), above: u32) -> (Option<Dropped>, Option<String>) {
    on_drop_with(doc, page, id, at, above, None)
}

/// [`on_drop`] with the page's positions `known`, read in the same edit before the drop (the rule read them): the link reads them from there and not from a walk of the
/// page, when every one of them is still where the read found it.
pub(crate) fn on_drop_with(
    doc: &mut Document,
    page: u32,
    id: u32,
    at: (f64, f64),
    above: u32,
    known: Option<&[Position]>,
) -> (Option<Dropped>, Option<String>) {
    if !is_new_position(doc, page, id) {
        return (None, None);
    }
    let mut trial = doc.clone();
    match dropped_with(&mut trial, page, id, at, above, known) {
        Ok(Some(done)) => {
            *doc = trial;
            (Some(done), None)
        }
        Ok(None) => (None, None),
        Err(problem) => (None, Some(format!("the position was left where it was dropped and not linked to a manager: {}", problem.message))),
    }
}

/// A position `id` was just dropped at `at` (the page's drawing units): when the point is inside another position's box, links it as that position's report and lays the chart out again.
/// `None` when the shape is no position or the point is on no other one. The `ID` of the connector is above `above`.
pub fn dropped(doc: &mut Document, page: u32, id: u32, at: (f64, f64), above: u32) -> Result<Option<Dropped>, Problem> {
    dropped_with(doc, page, id, at, above, None)
}

/// The positions `known` (read before the drop of `id`, in the same edit) and the new one, the last shape of the page: `None` when one of them is no longer where the read found
/// it (the edit moved the page's list), or the new shape is not last, so the caller reads the page again.
fn known_and_new(doc: &Document, page: u32, id: u32, known: &[Position]) -> Option<Vec<Position>> {
    let p = doc.page(page)?;
    let still = |position: &Position| {
        position.at.owner == Owner::Page(page)
            && matches!(position.at.path.as_slice(), [i] if usize::try_from(*i).ok().and_then(|i| p.shapes.get(i)).is_some_and(|s| s.id == position.id))
    };
    if !known.iter().all(still) {
        return None;
    }
    let last = p.shapes.len().checked_sub(1)?;
    let shape = p.shapes.get(last).filter(|s| s.id == id)?;
    let at = ShapeRef::top(Owner::Page(page), u32::try_from(last).ok()?);
    let kind = kind_at(doc, shape, &at)?;
    let mut all = known.to_vec();
    all.push(Position { id, at, kind });
    Some(all)
}

/// [`dropped`] with the positions `known` read before the drop ([`on_drop_with`]).
fn dropped_with(doc: &mut Document, page: u32, id: u32, at: (f64, f64), above: u32, known: Option<&[Position]>) -> Result<Option<Dropped>, Problem> {
    let all = match known.and_then(|known| known_and_new(doc, page, id, known)) {
        Some(all) => all,
        None => positions(doc, page)?,
    };
    if !all.iter().any(|p| p.id == id) {
        return Ok(None);
    }
    let Some(manager) = position_under(doc, &all, at, id) else { return Ok(None) };
    let linked = link(doc, page, id, manager, above)?;
    let laid = lay_out(doc, page, &ChartRequest::default())?;
    Ok(Some(Dropped { manager, linked, laid }))
}

/// Moves `id` to a place that is past every shape of `siblings` along the flow and across it (in the layout's frame): the last of them in any order the layout reads.
fn set_last(doc: &mut Document, page: u32, id: u32, siblings: &[u32], flow: Direction) -> Result<(), Problem> {
    // Each shape's place comes from the page's one list of positions, read once now (the edits before this one moved shapes in the page's list): a search from the top of the page for each
    // of a manager's reports would be a walk of the page for each.
    let fresh = positions(doc, page)?;
    let at_of: HashMap<u32, &ShapeRef> = fresh.iter().map(|p| (p.id, &p.at)).collect();
    let reader = Reader::new(doc);
    let centre = |shape: u32| -> Option<(f64, f64)> {
        let corners = reader.corners(at_of.get(&shape)?);
        let (x, y) = corners.iter().fold((0.0, 0.0), |a, c| (a.0 + c.0 / 4.0, a.1 + c.1 / 4.0));
        (x.is_finite() && y.is_finite()).then_some((x, y))
    };
    let to_frame = |(x, y): (f64, f64)| match flow {
        Direction::TopToBottom => (x, -y),
        Direction::BottomToTop => (x, y),
        Direction::LeftToRight => (-y, x),
        Direction::RightToLeft => (-y, -x),
    };
    let to_page = |(c, m): (f64, f64)| match flow {
        Direction::TopToBottom => (c, -m),
        Direction::BottomToTop => (c, m),
        Direction::LeftToRight => (m, -c),
        Direction::RightToLeft => (-m, -c),
    };
    let Some(own) = centre(id) else { return Ok(()) };
    let (mut c, mut m) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for s in siblings {
        if let Some(p) = centre(*s) {
            let (sc, sm) = to_frame(p);
            c = c.max(sc);
            m = m.max(sm);
        }
    }
    if !(c.is_finite() && m.is_finite()) {
        return Ok(());
    }
    let (past_c, past_m) = (c + 1.0, m + 1.0);
    let want = to_page((past_c, past_m));
    let (dx, dy) = (want.0 - own.0, want.1 - own.1);
    if dx.abs() > 1.0e-9 || dy.abs() > 1.0e-9 {
        move_shapes(doc, page, &[id], dx, dy)?;
    }
    Ok(())
}
