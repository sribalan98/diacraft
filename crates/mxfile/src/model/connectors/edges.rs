//! Connectors: each a 1-D shape with its ends glued, its route, its line ends and its labels.
//!
//! They are made before the shapes of a page, so that the rows they add to a shape's connection points ([`points`](super::points)) are there when it is made.
//! The frame is the one `connector.add` and the `.odg` reader write, in its group's frame inside a group. The ends are
//! [`ends`](super::ends) and [`onto`], the route [`route`] and the line ends [`arrows`](super::arrows). A label other than the
//! connector's own text is a text shape tied to the route by formula, so that it moves when the connector is routed again; past
//! `Limits::max_tied_labels` a page, the rest hold plain values. The page's `Connect` rows and the connectors to route stay in the order of the connectors.
//!
//! **Work.** Each connector is charged by its points, its ends and the cells it makes; a label by one binary search of the route, which is measured once for the
//! connector; a shape's rows are looked up in a grid. Nothing walks the route again for each label, nor the rows again for each end.

mod label_box;
mod label_ways;
mod line;
mod page;
mod space;

use label_box::box_cells;
use label_ways::LabelWays;
pub(in crate::model) use line::Line;
pub(in crate::model) use page::Page;
pub(in crate::model) use space::Space;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use diacraft_doc::{Cell as DocCell, CellAddr, Connect, Lookup, RawAttrs, RowKey, Section, Shape};
use diacraft_doc::{ShapeList, ShapeType, Sheet, Value as DocValue, round9};
use diacraft_sort::SharedSort as _;

use super::arrows::{Mark, arrow_size};
use super::ends::{Conn, Ctx, End, Glue, Resolved};
use super::labels::Way;
use super::onto::{self, Rounds, Target};
use super::route::{self, Kind};
use crate::error::DrawioError;
use crate::model::contents::text::{Block, TextIn};
use crate::model::drawing::groups::{self, Frame};
use crate::model::figures::outlines::{self, Box2, Ctx as OutlineCtx, Family, Marks};
use crate::model::passes::walk::{Place, Walk};
use crate::model::{Builder, PageFacts, ShapeOut, contents::data::Props, passes::cost, warn};
use crate::model::{contents, figures, passes, passes::shapes::ROOT_LINKS};
use crate::read::cells::{Cell, CellId, Graph, Link, Role};
use crate::read::geom::{Geometry, Pt, anchor_t, clamp_px};
use crate::report::{Anchor, LabelTurn, OnConnector, Reading, ToRoute, Unit, page_case};
use crate::style::{CellKind, Colour, Direction, Key, Paints, Parent, Spec, Style, Value as StyleValue};

/// The `ToPart` of a connection point's row: 100 plus its `IX`.
const TO_PART_BASE: u32 = 100;

/// What the page tells the connectors, together.
struct Ex<'a, 'f> {
    cx: Ctx<'a>,
    facts: &'a PageFacts<'f>,
    space: &'a Space,
}

/// What the pass over a page's connectors reads: the page's cells, what the walk found of them and what the page tells.
#[derive(Clone, Copy)]
struct Pass<'a, 'f> {
    graph: &'a Graph,
    walk: &'a Walk,
    facts: &'a PageFacts<'f>,
}

/// What the pass over a page's connectors makes, and the ends on connectors that wait.
struct Making<'m> {
    built: &'m mut Built,
    spliced: &'m mut Spliced,
    page: &'m mut Page,
    rounds: Rounds,
}

/// A connector read as far as its ends, at place `pos` of the walk's list.
struct Draft<'a> {
    pos: usize,
    cell: &'a Cell,
    cid: CellId,
    place: Place,
    style: Arc<Style>,
    paints: Paints,
    /// Its waypoints, on the page.
    mids: Vec<Pt>,
    kind: Kind,
    space: Space,
}

/// What a connector is made from: its cell and place, its style and colours, the kind of its route and whether the person's waypoints or the engine's router make it.
struct Made<'a> {
    cell: &'a Cell,
    /// The connector's place in the page's list.
    cid: CellId,
    place: Place,
    style: Arc<Style>,
    paints: Paints,
    kind: Kind,
    /// The route is the person's: `ConFixedCode` 3.
    hand: bool,
    /// The engine routes it at import.
    by_engine: bool,
    /// An end of it is on another connector.
    on_connector: bool,
    /// Ends are to be placed on it, whose rows go in a section it gets after it is made.
    wanted: bool,
    /// The cell is hidden (`visible="0"`, and not below a container that opened).
    hidden: bool,
    /// The straight span between terminal faces for a sized vertex attached to the connector.
    vertex_span: Option<[Pt; 2]>,
}

/// The labels of a connector: the cell that is its text (its own label has none, so the first label cell with a text), and the others that are shapes.
struct Parts {
    text: Option<CellId>,
    rest: Vec<CellId>,
}

/// The shapes made so far, by the index of their cell.
type Built = [Option<Arc<Shape>>];

/// The shapes a cell hands to its parent besides itself: the members of a cell that is no shape, the labels after a connector.
type Spliced = HashMap<usize, Vec<Arc<Shape>>>;

/// The frame's size and rotations, whether tied, the anchor and mapped place a label shape's cells need.
type CellsPlace = ((f64, f64), (f64, f64), bool, (f64, f64), Pt, (f64, f64));

impl Anchor {
    /// The `User` rows that hold the inputs, in the order `t`, `d`, the offset across and up. The two text pins hold the result for the current route.
    pub const ROWS: [&str; 4] = ["DiaCraftLabelFraction", "DiaCraftLabelLeft", "DiaCraftLabelOffsetX", "DiaCraftLabelOffsetY"];

    /// Writes the rows, the default place (half along, no distance, no offset) too: a connector with no rows is placed by at the middle of its middle leg at the next
    /// route, which is not where the file has its label on an uneven route.
    fn store(&self, sheet: &mut Sheet) {
        for (row, value) in Self::ROWS.into_iter().zip([self.t, self.d, self.offset.0, self.offset.1]) {
            passes::kit::user_row(sheet, row, &value.to_string());
        }
    }

    /// The authored position for the next reroute. All four cells must be present and valid together.
    /// A connector whose text a draw.io file did not give has none of them and uses.
    pub fn from_sheet(sheet: &Sheet) -> Option<Self> {
        let read = |row| {
            let Lookup::Found(cell) = sheet.lookup(&CellAddr::in_row("User", None, RowKey::name(row), "Value")) else { return None };
            cell.value.as_ref()?.number().filter(|_| cell.error.is_none())
        };
        let [fraction, left, x, y] = Self::ROWS;
        Self::from_components(read(fraction)?, read(left)?, (read(x)?, read(y)?))
    }

    /// Admit a saved anchor as a whole. A bad cell must never feed a partial anchor into a reroute.
    fn from_components(t: f64, d: f64, offset: (f64, f64)) -> Option<Self> {
        ((0.0..=1.0).contains(&t) && d.is_finite() && offset.0.is_finite() && offset.1.is_finite()).then_some(Self { t, d, offset })
    }
}

impl Builder {
    /// Translate the cached page coordinates of an edge or its sibling label into the final tile grid.
    /// Its formulas, text-block cells and local route geometry still describe the same shape.
    pub(in crate::model) fn shift_edge_shape(
        &mut self,
        reading: &mut Reading<'_>,
        shape: &mut Arc<Shape>,
        dx: f64,
        dy: f64,
    ) -> Result<(), DrawioError> {
        reading.charge(Unit::ModelItems, 6)?;
        let cells = &mut Arc::make_mut(&mut Arc::make_mut(shape).sheet).cells;
        for (names, delta) in [(["PinX", "BeginX", "EndX"], dx), (["PinY", "BeginY", "EndY"], dy)] {
            if delta == 0.0 {
                continue;
            }
            for name in names {
                let Some(value) = cells.get_mut(name).and_then(|c| c.value.as_mut()) else { continue };
                let Some(n) = value.number() else { continue };
                let shifted = DocValue::number9(n + delta);
                // The cell and its original cache are already in the tally. Allow for any growth of the replacement string.
                self.tally.charge(cost::text_bytes(shifted.text().len()).saturating_sub(cost::text_bytes(value.text().len())))?;
                *value = shifted;
            }
        }
        Ok(())
    }

    /// Makes every connector of the page, and the shapes of its labels, into `built` (the connector at its own place) and `spliced` (the labels, after it): the second pass takes them to
    /// the members of their parents in drawing order. The connectors that end on no connector are made first, in drawing order; those that do follow in the rounds.
    pub(in crate::model) fn make_edges(
        &mut self,
        reading: &mut Reading<'_>,
        graph: &Graph,
        walk: &Walk,
        facts: &PageFacts<'_>,
        out: (&mut Built, &mut Spliced),
        page: &mut Page,
    ) -> Result<(), DrawioError> {
        let (built, spliced) = out;
        let pass = Pass { graph, walk, facts };
        let mut making = Making { built, spliced, page, rounds: Rounds::new(graph, &walk.connectors) };
        let listed = reading.report.to_route.len();
        let mut whole = Vec::new();
        for pos in 0..walk.connectors.len() {
            if making.rounds.waits(pos) {
                continue;
            }
            let Some(draft) = self.draft(reading, pass, pos)? else { continue };
            self.complete(reading, pass, &mut making, draft, [None, None])?;
            whole.push(pos);
        }
        if making.rounds.is_empty() {
            return Ok(());
        }
        self.make_on_connectors(reading, pass, &mut making, whole)?;
        // The rows and the list stay in the order of the connectors, whose ids are in drawing order.
        making.page.connects.shared_sort_by_key(|c| (c.from_sheet, c.from_part));
        if let Some(these) = reading.report.to_route.get_mut(listed..) {
            these.shared_sort_by_key(|next| next.id);
        }
        Ok(())
    }

    /// The connectors that end on connectors, in rounds: each round places every end whose terminal connector is made (`whole`, the ones the round before made) and makes the
    /// connectors whose last waiting end that was. A connector with an end still waiting when a round places none (a loop of connectors, or one that waits on a loop) is made with that end
    /// free. Last, the connectors ends were placed on get the rows those ends added.
    fn make_on_connectors<'a>(
        &mut self,
        reading: &mut Reading<'_>,
        pass: Pass<'a, '_>,
        making: &mut Making<'_>,
        mut whole: Vec<usize>,
    ) -> Result<(), DrawioError> {
        let mut held: HashMap<usize, (Draft<'a>, [Option<End>; 2])> = HashMap::new();
        loop {
            let ends = making.rounds.round(&whole);
            if ends.is_empty() {
                break;
            }
            whole.clear();
            for (pos, which, on) in ends {
                let (draft, given) = match held.entry(pos) {
                    Entry::Occupied(slot) => slot.into_mut(),
                    Entry::Vacant(slot) => {
                        let Some(draft) = self.draft(reading, pass, pos)? else { continue };
                        slot.insert((draft, [None, None]))
                    }
                };
                if let Some(target) = making.rounds.target(on)
                    && let Some(slot) = given.get_mut(which.index())
                {
                    *slot = target.place(reading, &draft.style, which)?;
                }
                if making.rounds.placed(pos) {
                    whole.push(pos);
                }
            }
            whole.sort_unstable();
            for pos in &whole {
                if let Some((draft, given)) = held.remove(pos) {
                    self.complete(reading, pass, making, draft, given)?;
                }
            }
        }
        for pos in making.rounds.left() {
            let (draft, given) = match held.remove(&pos) {
                Some(found) => found,
                None => {
                    let Some(draft) = self.draft(reading, pass, pos)? else { continue };
                    (draft, [None, None])
                }
            };
            self.complete(reading, pass, making, draft, given)?;
        }
        for (pos, target) in making.rounds.take_targets() {
            let Some(shape) = pass.walk.connectors.get(pos).and_then(|c| making.built.get_mut(c.index())).and_then(Option::as_mut) else { continue };
            self.add_rows(reading, &target, shape)?;
        }
        Ok(())
    }

    /// The connector at place `pos` of the walk's list, read as far as its ends: its style and colours, its waypoints on the page and the kind of its route.
    fn draft<'a>(&mut self, reading: &mut Reading<'_>, pass: Pass<'a, '_>, pos: usize) -> Result<Option<Draft<'a>>, DrawioError> {
        let Pass { graph, walk, facts } = pass;
        let Some(cid) = walk.connectors.get(pos).copied() else { return Ok(None) };
        let (Some(cell), Some(place)) = (graph.cell(cid), walk.places.get(cid.index()).copied()) else { return Ok(None) };
        let group = place.group.checked_sub(1).and_then(|g| walk.places.get(g as usize)).map(|g| Frame { rect: g.rect, rotation: g.rotation });
        let space = Space { group, origin: facts.layout.origin, height: facts.layout.height };
        let style = self.styles.resolve(Some(&cell.style), CellKind::Connector, reading)?;
        let paints = Self::paints_of(graph, cell, &style, &walk.paints);
        let mids = self.waypoints(reading, cell, place.frame)?;
        let same = matches!((cell.source, cell.target), (Link::Cell(a), Link::Cell(b)) if a == b);
        let kind = route::kind_of(&style, same, mids.len());
        Ok(Some(Draft { pos, cell, cid, place, style, paints, mids, kind, space }))
    }

    /// The connector of `draft` with its ends placed, `given` those on other connectors: made into `built` and `spliced`, listed when it ends on a connector, and measured when ends wait to
    /// be placed on it.
    fn complete(
        &mut self,
        reading: &mut Reading<'_>,
        pass: Pass<'_, '_>,
        making: &mut Making<'_>,
        draft: Draft<'_>,
        given: [Option<End>; 2],
    ) -> Result<(), DrawioError> {
        let Pass { graph, walk, facts } = pass;
        let Draft { pos, cell, cid, place, style, paints, mids, kind, space } = draft;
        let ex = Ex { cx: Ctx { graph, walk }, facts, space: &space };
        let conn = Conn { cell, style: &style, frame: place.frame, mids: &mids, looped: kind == Kind::Loop };
        let resolved = self.resolve_ends(reading, making.page, &ex.cx, &conn, given)?;
        for _ in resolved.unresolved.iter().filter(|u| **u) {
            let label = &self.label;
            reading.note_lazy(warn::END_UNRESOLVED, || page_case(label, &cell.id));
        }
        let route = self.route_of(reading, &style, kind, &resolved, &mids)?;
        let vertex_span = if kind == Kind::RightAngle && !mids.is_empty() && !graph.children(cid).is_empty() {
            vertex_span(reading, &ex.cx, &conn, &resolved, &route)?
        } else {
            None
        };
        let targets = given.map(|end| match end.map(|end| end.glue) {
            Some(Glue::Point(id, _)) => Some(id),
            _ => None,
        });
        let on_connector = targets.iter().any(Option::is_some);
        let made = Made {
            cell,
            cid,
            place,
            style: style.clone(),
            paints,
            kind,
            hand: !mids.is_empty() || kind == Kind::Loop,
            by_engine: route::is_routed_by_engine(kind, mids.len()) && resolved.ends.iter().all(|e| e.placed),
            on_connector,
            wanted: making.rounds.wanted(pos),
            hidden: facts.hidden_sole_layer || place.hidden,
            vertex_span,
        };
        let (shape, labels) = self.assemble(reading, &ex, making.page, (cid, &made), &resolved, &route)?;
        if on_connector {
            reading.report.on_connectors.push(OnConnector { page: facts.position, id: place.id, targets });
        }
        if made.wanted {
            let [begin, end] = &resolved.ends;
            let points: Vec<Pt> = std::iter::once(begin.at).chain(mids.iter().copied()).chain(std::iter::once(end.at)).collect();
            let line = Line { begin: space.map(begin.at), end: space.map(end.at) };
            let target = Target::new(reading, place.id, &points, onto::Axes { space, line })?;
            making.rounds.add_target(pos, target);
        }
        if let Some(slot) = making.built.get_mut(cid.index()) {
            *slot = Some(shape);
        }
        if !labels.is_empty() {
            making.spliced.insert(cid.index(), labels);
        }
        Ok(())
    }

    /// The waypoints of the connector on the page, in px: its geometry's points added to where the geometry's origin is, held within the cap of a coordinate.
    fn waypoints(&mut self, reading: &mut Reading<'_>, cell: &Cell, frame: Pt) -> Result<Vec<Pt>, DrawioError> {
        let Some(g) = cell.geometry.as_deref() else { return Ok(Vec::new()) };
        reading.charge(Unit::ModelItems, u64::try_from(g.points.len()).unwrap_or(u64::MAX))?;
        Ok(g.points.iter().map(|p| Pt { x: clamp_px(frame.x + p.x), y: clamp_px(frame.y + p.y) }).collect())
    }

    /// The route of the connector on the page: the begin, the waypoints and the end joined by its style.
    fn route_of(&mut self, reading: &mut Reading<'_>, style: &Style, kind: Kind, resolved: &Resolved, mids: &[Pt]) -> Result<Vec<Pt>, DrawioError> {
        let [begin, end] = &resolved.ends;
        reading.charge(Unit::ModelItems, 4u64.saturating_mul(u64::try_from(mids.len().saturating_add(2)).unwrap_or(u64::MAX)))?;
        let mut points = Vec::with_capacity(mids.len().saturating_add(2));
        points.push(begin.at);
        points.extend_from_slice(mids);
        points.push(end.at);
        let upright = style.text(Key::Elbow) == Some("vertical");
        Ok(match kind {
            Kind::Straight | Kind::Curved { right_angle: false } => points,
            Kind::RightAngle | Kind::Curved { right_angle: true } => route::right_angle(&points, begin.axis, end.axis, upright),
            Kind::Loop => route::loop_route(begin.at, end.at),
        })
    }

    /// Puts the connector's cells together, charges them, and makes the shapes of its labels.
    fn assemble(
        &mut self,
        reading: &mut Reading<'_>,
        ex: &Ex<'_, '_>,
        page: &mut Page,
        (cid, made): (CellId, &Made<'_>),
        resolved: &Resolved,
        route: &[Pt],
    ) -> Result<(Arc<Shape>, Vec<Arc<Shape>>), DrawioError> {
        let line = Line { begin: ex.space.map(resolved.ends[0].at), end: ex.space.map(resolved.ends[1].at) };
        let ways = LabelWays { connector: Way::new(route), vertex: made.vertex_span.as_ref().map(|span| Way::new(span)) };
        let parts = self.label_parts(reading, ex, cid, made.cell)?;
        let mut out = ShapeOut {
            id: made.place.id,
            sheet: Sheet { links: ROOT_LINKS, ..Sheet::default() },
            text: None,
            foreign: None,
            props: contents::data::Props::default(),
        };
        self.frame_cells(&mut out.sheet, resolved, &line)?;
        // Routable, and dynamic glue allowed: the two cells a connector DiaCraft makes holds (as `connector.add` writes them).
        out.sheet.cells.put("ObjType", DocCell::number(2.0));
        out.sheet.cells.put("GlueType", DocCell::number(2.0));
        if ex.facts.layered {
            out.sheet.cells.put("LayerMember", DocCell::text_constant(&made.place.layer.to_string()));
        }
        self.line_cells(reading, &mut out.sheet, made);
        self.route_section(&mut out.sheet, made, route, ex.space, &line)?;
        contents::data::write(self, reading, &mut out, ex.facts, (made.cell, made.cid))?;
        let anchor = self.connector_text(reading, ex, page, &mut out, (made, parts.text), (&ways, &line))?;
        if let Some(anchor) = &anchor {
            anchor.store(&mut out.sheet);
        }
        if made.wanted {
            // The place in the sheet's list for the `Connection` section the ends on this connector give it, so that it is paid for with the sheet.
            out.sheet.sections.reserve_exact(1);
        }
        let shape = self.finish_shape(reading, out)?;
        for (begin, end) in [(true, &resolved.ends[0]), (false, &resolved.ends[1])] {
            if let Some(row) = connect_row(made.place.id, begin, end.glue) {
                reading.charge(Unit::ModelItems, 1)?;
                self.tally.charge(cost::connect())?;
                page.connects.push(row);
            }
        }
        if made.by_engine {
            reading.report.to_route.push(ToRoute { page: ex.facts.position, id: made.place.id, label: anchor });
        }
        let mut labels = Vec::new();
        for label in parts.rest {
            let Some(l) = ex.cx.graph.cell(label) else { continue };
            labels.push(self.label_shape(reading, ex, page, made, (label, l), &ways)?);
        }
        Ok((shape, labels))
    }

    /// The labels of the connector `cid`: which cell is its text, which are shapes; the cells below a label, and the children that are no label, are left out and counted.
    fn label_parts(&mut self, reading: &mut Reading<'_>, ex: &Ex<'_, '_>, cid: CellId, cell: &Cell) -> Result<Parts, DrawioError> {
        let graph = ex.cx.graph;
        let children = graph.children(cid);
        reading.charge(Unit::ModelItems, u64::try_from(children.len()).unwrap_or(u64::MAX))?;
        let own = has_text(cell);
        let mut parts = Parts { text: None, rest: Vec::new() };
        for child in children {
            let Some(c) = graph.cell(*child) else { continue };
            if !is_label(c.role) {
                self.drop_cells(reading, graph, *child, true)?;
                continue;
            }
            self.drop_cells(reading, graph, *child, false)?;
            if !own && parts.text.is_none() && has_text(c) && !has_border(c) {
                parts.text = Some(*child);
            } else if has_text(c) || c.user.is_some() {
                parts.rest.push(*child);
            }
        }
        Ok(parts)
    }

    /// Counts the cells below `id` (and `id` itself when `with_self`) as left out, `drawio_cell_dropped`: each is visited once.
    fn drop_cells(&mut self, reading: &mut Reading<'_>, graph: &Graph, id: CellId, with_self: bool) -> Result<(), DrawioError> {
        let mut stack: Vec<CellId> = if with_self { vec![id] } else { graph.children(id).to_vec() };
        while let Some(top) = stack.pop() {
            reading.charge(Unit::ModelCells, 1)?;
            let label = &self.label;
            let name = graph.cell(top).map_or("", |c| c.id.as_str());
            reading.note_lazy(crate::read::cells::warn::CELL_DROPPED, || page_case(label, name));
            stack.extend(graph.children(top).iter().copied());
        }
        Ok(())
    }

    /// The charge of a finished shape, and the shape.
    fn finish_shape(&mut self, reading: &mut Reading<'_>, mut out: ShapeOut) -> Result<Arc<Shape>, DrawioError> {
        out.sheet.fit_string_units();
        let (bytes, items) = cost::sheet(&out.sheet);
        reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
        let paid = std::mem::take(&mut self.paid);
        self.tally.charge(bytes.saturating_sub(paid).saturating_add(cost::shape(0)))?;
        self.let_go(&mut out.sheet, bytes, true)?;
        Ok(Arc::new(Shape {
            kind: ShapeType::Shape,
            sheet: Arc::new(out.sheet),
            text: out.text,
            foreign: out.foreign,
            children: ShapeList::default(),
            ..Shape::new(out.id)
        }))
    }

    /// The frame cells (the formulas of `connector.add`): the ends, the middle, the width, the direction and the pin.
    fn frame_cells(&mut self, sheet: &mut Sheet, resolved: &Resolved, line: &Line) -> Result<(), DrawioError> {
        let [begin, end] = &resolved.ends;
        for (names, glue, at) in [(("BeginX", "BeginY"), begin.glue, line.begin), (("EndX", "EndY"), end.glue, line.end)] {
            let (x, y) = match glue {
                Glue::Point(id, ix) => {
                    let f = glue_formula(id, ix);
                    (self.forms().length(&f, at.0)?, self.forms().length(&f, at.1)?)
                }
                Glue::Whole(_) | Glue::Free => (DocCell::inches(at.0), DocCell::inches(at.1)),
            };
            sheet.cells.put(names.0, x);
            sheet.cells.put(names.1, y);
        }
        let (b, e) = (line.begin, line.end);
        let (mid, width) = (((b.0 + e.0) / 2.0, (b.1 + e.1) / 2.0), line.width());
        let mut f = self.forms();
        sheet.cells.put("PinX", f.length("(BeginX+EndX)/2", mid.0)?);
        sheet.cells.put("PinY", f.length("(BeginY+EndY)/2", mid.1)?);
        sheet.cells.put("Width", f.length("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", width)?);
        sheet.cells.put("Height", DocCell::inches(0.0));
        sheet.cells.put("LocPinX", f.length("Width*0.5", width / 2.0)?);
        sheet.cells.put("LocPinY", f.length("Height*0.5", 0.0)?);
        sheet.cells.put("Angle", f.formula("ATAN2(EndY-BeginY,EndX-BeginX)", line.angle(), Some("DEG"))?);
        Ok(())
    }

    /// The line, its bends, the line ends, the route's style and its fixing, the protection and a hidden connector's text (M-PROTECT).
    fn line_cells(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, made: &Made<'_>) {
        let style = &made.style;
        figures::fill::line(sheet, style, made.paints.stroke);
        // **No Fill** (ours; no spec row sets it): a connector DiaCraft makes has `FillPattern` 0, so that a hollow line end takes the fill of the shape it belongs to and is
        // see-through until a fill colour is picked. A file gives a connector no fill, so every connector has it, whatever its style says (as `connector.add` writes it).
        sheet.cells.put("FillPattern", DocCell::number(0.0));
        if let Some(radius) = style.bend_radius() {
            sheet.cells.put("Rounding", DocCell::inches(round9(radius / 100.0)));
        }
        self.arrow_cells(reading, sheet, made);
        if style.text(Key::JumpStyle).is_some() {
            // Line jumps have no place in the model (Q-M7): the connector is drawn with none, and the loss is counted.
            let label = &self.label;
            reading.note_lazy(warn::JUMP_DROPPED, || page_case(label, &made.cell.id));
        }
        let (route_style, ext) = match made.kind {
            Kind::Straight => (2.0, 1.0),
            Kind::RightAngle | Kind::Loop => (1.0, 1.0),
            Kind::Curved { .. } => (1.0, 2.0),
        };
        sheet.cells.put("ShapeRouteStyle", DocCell::number(route_style));
        sheet.cells.put("ConLineRouteExt", DocCell::number(ext));
        if made.hand {
            sheet.cells.put("ConFixedCode", DocCell::number(3.0));
        } else if made.by_engine {
            sheet.cells.put("ConFixedCode", DocCell::number(0.0));
        }
        figures::protect::write(sheet, style);
        if made.hidden {
            sheet.cells.put("HideText", DocCell::number(1.0));
        }
    }

    /// The marks at the ends: the end's always (a style that says `none` must override what a style sheet might give), the begin's when it has one; the size classes; a mark
    /// that the model draws as something near is counted.
    fn arrow_cells(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, made: &Made<'_>) {
        let style = &made.style;
        for (begin, mark_key, fill_key, code_cell, size_cell) in [
            (true, Key::StartArrow, Key::StartFill, "BeginArrow", "BeginArrowSize"),
            (false, Key::EndArrow, Key::EndFill, "EndArrow", "EndArrowSize"),
        ] {
            let mark = Mark::of(style.text(mark_key));
            let filled = style.flag(fill_key);
            let code = mark.code(filled);
            if mark.approximate(filled) {
                let label = &self.label;
                reading.note_lazy(warn::ARROW_APPROXIMATED, || page_case(label, &made.cell.id));
            }
            if code != 0 || !begin {
                sheet.cells.put(code_cell, DocCell::number(f64::from(code)));
            }
            if code != 0 {
                sheet.cells.put(size_cell, DocCell::number(f64::from(arrow_size(style.marker_size(begin), style.stroke_width()))));
            }
        }
    }

    /// The route's `Geometry` section: an open path with no fill, its rows in the connector's own frame, the last row's `X` following `Width` for a route the person set.
    fn route_section(&mut self, sheet: &mut Sheet, made: &Made<'_>, route: &[Pt], space: &Space, line: &Line) -> Result<(), DrawioError> {
        let local: Vec<(f64, f64)> = route.iter().map(|p| line.to_frame(space.map(*p))).collect();
        let mut section = Section::new("Geometry", Some(0));
        section.cells.put("NoFill", DocCell::number(1.0));
        if made.hidden {
            section.cells.put("NoShow", DocCell::number(1.0));
        }
        // A route set by hand keeps its end on the connector's end when the ends move; so does the route of a connector on a connector, whose end follows that one.
        section.rows = route::rows(&mut self.forms(), &local, matches!(made.kind, Kind::Curved { .. }), made.hand || made.on_connector)?.into();
        sheet.sections.push(Arc::new(section));
        passes::kit::user_row(sheet, "DiaCraftRoute", "1");
        Ok(())
    }

    /// The text of the connector: its own label, or the first label cell, put where its anchor is on the route; the block of a connector with none is the middle of the
    /// connector, as `connector.add` makes it. → where the label sits, for the engine to put it back after it routes the connector.
    fn connector_text(
        &mut self,
        reading: &mut Reading<'_>,
        ex: &Ex<'_, '_>,
        page: &mut Page,
        out: &mut ShapeOut,
        (made, label): (&Made<'_>, Option<CellId>),
        (ways, line): (&LabelWays<'_>, &Line),
    ) -> Result<Option<Anchor>, DrawioError> {
        let width = line.width();
        let label_cell = label.and_then(|id| ex.cx.graph.cell(id));
        if label_cell.is_none() && !has_text(made.cell) {
            let mut f = self.forms();
            let cells = &mut out.sheet.cells;
            cells.put("TxtPinX", f.length("Width*0.5", width / 2.0)?);
            cells.put("TxtPinY", f.length("Height*0.5", 0.0)?);
            cells.put("TxtLocPinX", f.length("TxtWidth*0.5", width / 2.0)?);
            cells.put("TxtLocPinY", f.length("TxtHeight*0.5", 0.0)?);
            cells.put("TxtWidth", f.length("Width*1", width)?);
            cells.put("TxtHeight", f.length("Height*1", 0.0)?);
            return Ok(None);
        }
        let source = label_cell.unwrap_or(made.cell);
        let g = geometry_of(source);
        let styled = label_cell.map(|l| self.styles.resolve(Some(&l.style), CellKind::Shape, reading)).transpose()?;
        let child = styled.as_deref().filter(|s| vertex_box(source, s, &g));
        let (style, rotation_read) = made.style.connector_label_style(styled.as_deref());
        let turn = turn_of(rotation_read);
        let label_rotation = turn.unwrap_or(0.0);
        let (at, offset) = ways.place(&g, child.is_some(), true);
        let height = if child.is_some() { g.height } else { 0.0 };
        // `horizontal=0` turns the block a quarter anticlockwise on the page, draw.io's -90 degrees,
        // as the vertex path turns a shape's own block. The page holds it as it is turned.
        let quarter = if style.flag(Key::Horizontal) { 0.0 } else { 90.0 };
        page.label_box(at, g.width, height, label_rotation + quarter);
        // The text transform includes the connector's Angle. Cancel it as the endpoints move,
        // keeping the label child's clockwise rotation and compensating for the enclosing group.
        let rotation = ex.space.group.map_or(0.0, |g| g.rotation) - label_rotation + quarter;
        let text_angle = format!("IF(FlipX=FlipY,1,-1)*({rotation} deg-Angle)");
        let (lx, ly) = line.to_frame(ex.space.map(at));
        let text_width = round9(g.width / 100.0);
        let mut f = self.forms();
        let cells = &mut out.sheet.cells;
        cells.put("TxtPinX", DocCell::inches(round9(lx)));
        cells.put("TxtPinY", DocCell::inches(round9(ly)));
        if text_width > 0.0 {
            cells.put("TxtWidth", DocCell::inches(text_width));
        } else {
            cells.put("TxtWidth", f.length("TEXTWIDTH(TheText)", 0.0)?);
        }
        cells.put("TxtLocPinX", f.length("TxtWidth*0.5", text_width / 2.0)?);
        cells.put("TxtLocPinY", f.length("TxtHeight*0.5", height / 200.0)?);
        if child.is_some() {
            cells.put("TxtHeight", DocCell::inches(height / 100.0));
        } else {
            cells.put("TxtHeight", f.length("Height*1", 0.0)?);
        }
        cells.put("TxtAngle", f.formula(&text_angle, rotation.to_radians() - line.angle(), Some("DEG"))?);
        let (text_paints, cid) = (label_cell.map_or(made.paints, |_| style.paints(Parent::Layer)), label.unwrap_or(made.cid));
        let input = TextIn { cell: source, cid, style, paints: &text_paints, block: Block::Connector, own: label_cell.is_none() };
        contents::text::write(self, reading, out, ex.facts, input)?;
        match label_background(&made.style, &made.paints) {
            Some(c) => out.sheet.cells.put("TextBkgnd", DocCell::text_constant(&c.to_hex())),
            None => {
                out.sheet.remove_cell(&CellAddr::direct("TextBkgnd"));
            }
        }
        let anchor = Anchor { t: anchor_t(g.x), d: round9(g.y / 100.0), offset: (round9(offset.x / 100.0), round9(-offset.y / 100.0)) };
        // Only a label cell's turn is tested against the line: draw.io never turns a connector's own label.
        if label_cell.is_some()
            && let Some(rotation) = turn
        {
            self.note_turn(
                reading,
                LabelTurn { page: ex.facts.position, connector: made.place.id, label: None, rotation, anchor: anchor.clone(), tied: true },
            )?;
        }
        Ok(Some(anchor))
    }

    /// Keeps a turned label for the engine to test against its line, charged to the model's memory.
    fn note_turn(&mut self, reading: &mut Reading<'_>, turn: LabelTurn) -> Result<(), DrawioError> {
        reading.charge(Unit::ModelItems, 1)?;
        self.tally.charge(std::mem::size_of::<LabelTurn>())?;
        reading.report.label_turns.push(turn);
        Ok(())
    }

    /// The shape of a label cell that is not the connector's text (§1.6): a text shape right after the connector with no fill and no line, tied to the route by formula while the page has
    /// room for another, else placed at its anchor as plain values and counted.
    fn label_shape(
        &mut self,
        reading: &mut Reading<'_>,
        ex: &Ex<'_, '_>,
        page: &mut Page,
        made: &Made<'_>,
        (lid, label): (CellId, &Cell),
        ways: &LabelWays<'_>,
    ) -> Result<Arc<Shape>, DrawioError> {
        let id = ex.cx.walk.places.get(lid.index()).map_or(0, |p| p.id);
        let style = self.styles.resolve(Some(&label.style), CellKind::Shape, reading)?;
        let text_style = if style.flag(Key::InheritText) { made.style.clone() } else { style.clone() };
        let g = geometry_of(label);
        let (w, h) = (round9(g.width / 100.0), round9(g.height / 100.0));
        let tied = page.tied < reading.limits.max_tied_labels;
        let vertex = vertex_box(label, &style, &g);
        let (at, offset) = ways.place(&g, vertex, !tied);
        let parent_rotation = ex.space.group.map_or(0.0, |g| g.rotation);
        let turn = if style.is_set(Key::Rotation) { turn_of(style.rotation()) } else { None };
        // A turn of whole turns is level, like a rotation of 0; a plain label with no rotation of its own follows its parent's frame.
        let label_rotation = if style.is_set(Key::Rotation) { turn.unwrap_or(0.0) } else { style.label_shape_rotation(vertex, parent_rotation) };
        page.label_box(at, g.width, g.height, label_rotation);
        if tied {
            page.tied = page.tied.saturating_add(1);
        } else {
            reading.note_lazy(warn::LABEL_NOT_TIED, || page_case(&self.label, &label.id));
        }
        let mut out = ShapeOut { id, sheet: Sheet { links: ROOT_LINKS, ..Sheet::default() }, text: None, foreign: None, props: Props::default() };
        self.label_cells(ex, made, &mut out, ((w, h), (parent_rotation, label_rotation), tied, (g.x, g.y), offset, ex.space.map(at)))?;
        self.label_box(&mut out, (&style, &text_style, (g.width, g.height), (w, h), made.hidden || !label.visible))?;
        if made.hidden || !label.visible {
            out.sheet.cells.put("HideText", DocCell::number(1.0));
        }
        contents::data::write(self, reading, &mut out, ex.facts, (label, lid))?;
        if let Some(rotation) = turn {
            let anchor = Anchor { t: anchor_t(g.x), d: round9(g.y / 100.0), offset: (0.0, 0.0) };
            self.note_turn(reading, LabelTurn { page: ex.facts.position, connector: made.place.id, label: Some(id), rotation, anchor, tied })?;
        }
        let input = TextIn { cell: label, cid: lid, style: &text_style, paints: &text_style.paints(Parent::Layer), block: Block::Label, own: true };
        contents::text::write(self, reading, &mut out, ex.facts, input)?;
        self.finish_shape(reading, out)
    }

    /// The frame and text block cells of a label shape, its pin by a point along the connector's path when tied or by its plain place when not.
    fn label_cells(&mut self, ex: &Ex<'_, '_>, made: &Made<'_>, out: &mut ShapeOut, p: CellsPlace) -> Result<(), DrawioError> {
        let ((w, h), (parent_rotation, label_rotation), tied, (gx, gy), offset, (ax, ay)) = p;
        let mut f = self.forms();
        let cells = &mut out.sheet.cells;
        cells.put("Width", DocCell::inches(w));
        cells.put("Height", DocCell::inches(h));
        if parent_rotation != label_rotation {
            cells.put("Angle", DocCell::angle((parent_rotation - label_rotation).to_radians()));
        }
        cells.put("LocPinX", f.length("Width*0.5", w / 2.0)?);
        cells.put("LocPinY", f.length("Height*0.5", h / 2.0)?);
        let (pin_x, pin_y) = if tied {
            let call = format!("POINTALONGPATH(Sheet.{}!Geometry1.Path,{},{})", made.place.id, arg(anchor_t(gx)), arg(round9(gy / 100.0)));
            // PAR returns the anchor in the label's parent frame. Carry the page-axis offset into the same axes.
            let offset = ex.space.group.map_or(offset, |group| groups::turn(offset, -group.rotation));
            let fx = plus(&format!("PNTX(PAR({call}))"), offset.x / 100.0);
            let fy = plus(&format!("PNTY(PAR({call}))"), -offset.y / 100.0);
            (f.length(&fx, ax)?, f.length(&fy, ay)?)
        } else {
            (DocCell::inches(ax), DocCell::inches(ay))
        };
        cells.put("PinX", pin_x);
        cells.put("PinY", pin_y);
        // The text block: the shape's own box, the text's own width when the geometry gives none, as the connector's label has it.
        cells.put("TxtPinX", f.length("Width*0.5", w / 2.0)?);
        cells.put("TxtPinY", f.length("Height*0.5", h / 2.0)?);
        cells.put("TxtLocPinX", f.length("TxtWidth*0.5", w / 2.0)?);
        cells.put("TxtLocPinY", f.length("TxtHeight*0.5", h / 2.0)?);
        cells.put("TxtWidth", if w > 0.0 { f.length("Width*1", w)? } else { f.length("TEXTWIDTH(TheText)", 0.0)? });
        cells.put("TxtHeight", f.length("Height*1", h)?);
        if ex.facts.layered {
            cells.put("LayerMember", DocCell::text_constant(&made.place.layer.to_string()));
        }
        Ok(())
    }

    /// The box of a label shape when its style gives it a border: its outline, paint and protection, and its size when it has none of its own.
    fn label_box(&mut self, out: &mut ShapeOut, p: (&Style, &Style, (f64, f64), (f64, f64), bool)) -> Result<(), DrawioError> {
        // A label with a border is a box, lined with it and filled with its background. Any other has no fill and no line: its box is there to be selected, and the text is drawn.
        let (style, text_style, (gw, gh), (w, h), hidden) = p;
        let border = style.paints(Parent::Layer).label_border;
        let filled = border.and(text_style.paints(Parent::Layer).label_background);
        let paths = outlines::paths(Family::Box, &OutlineCtx { style, w: gw, h: gh, direction: Direction::East, body_filled: false }, (false, false));
        let marks = Marks { no_fill: filled.is_none(), no_line: border.is_none(), hidden };
        out.sheet.sections.extend(outlines::sections(&mut self.forms(), &paths, Box2 { w, h, quarter: false }, marks)?);
        figures::protect::write(&mut out.sheet, style);
        if let Some(border) = border {
            box_cells(&mut out.sheet.cells, border, filled);
            // A box with no size of its own is as big as its text, as the file's border goes round the words.
            if w <= 0.0 {
                out.sheet.cells.put("Width", self.forms().length("TEXTWIDTH(TheText)", 0.0)?);
            }
            if h <= 0.0 {
                out.sheet.cells.put("Height", self.forms().length("TEXTHEIGHT(TheText,Width)", 0.0)?);
            }
        }
        Ok(())
    }
}

/// A provisional right-angle connector can have an extra lead along the face of a floating terminal.
/// For a vertex on a straight wire, the source span begins where the wire leaves that face. Keep the
/// connector's own geometry and all explicit waypoints, including a waypoint placed on a face.
fn vertex_span(reading: &mut Reading<'_>, cx: &Ctx<'_>, conn: &Conn<'_>, resolved: &Resolved, route: &[Pt]) -> Result<Option<[Pt; 2]>, DrawioError> {
    let on_face = |link: Link, glue: Glue, p: Pt, q: Pt| {
        let (Link::Cell(id), Glue::Whole(_)) = (link, glue) else { return false };
        let (Some(place), Some(Some(style))) = (cx.walk.places.get(id.index()), cx.walk.styles.get(id.index())) else { return false };
        // The swimlane's header is inside its rectangular attachment perimeter.
        if place.rotation != 0.0 || !matches!(Family::of(style.text(Key::Shape)), Family::Box | Family::Swimlane) {
            return false;
        }
        let r = place.rect;
        let (right, bottom) = (r.x + r.width, r.y + r.height);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        let inside = |a: f64, b: f64, lo: f64, hi: f64| lo <= a.min(b) && a.max(b) <= hi;
        (p.y == q.y && (near(p.y, r.y) || near(p.y, bottom)) && inside(p.x, q.x, r.x, right))
            || (p.x == q.x && (near(p.x, r.x) || near(p.x, right)) && inside(p.y, q.y, r.y, bottom))
    };
    let [begin, end] = &resolved.ends;
    let [_, next, ..] = route else { return Ok(None) };
    let [.., prev, _] = route else { return Ok(None) };
    let from = usize::from(Some(next) != conn.mids.first() && on_face(conn.cell.source, begin.glue, begin.at, *next));
    let trim_end = usize::from(Some(prev) != conn.mids.last() && on_face(conn.cell.target, end.glue, end.at, *prev));
    if from + trim_end == 0 {
        return Ok(None);
    }
    let Some(span) = route.get(from..route.len().saturating_sub(trim_end)) else { return Ok(None) };
    let (Some(&a), Some(&b)) = (span.first(), span.last()) else { return Ok(None) };
    if a == b || (a.x != b.x && a.y != b.y) {
        return Ok(None);
    }
    reading.charge(Unit::ModelItems, u64::try_from(span.len()).unwrap_or(u64::MAX))?;
    // Every intermediate waypoint must lie on the span, in order. A bend or a reversal is part of the route.
    let straight = span.windows(2).all(|pair| match pair {
        [p, q] if a.x == b.x => q.x == a.x && (q.y - p.y) * (b.y - a.y) >= 0.0,
        [p, q] => q.y == a.y && (q.x - p.x) * (b.x - a.x) >= 0.0,
        _ => false,
    });
    Ok(straight.then_some([a, b]))
}

/// A sized relative child with a shape of its own uses its offset for its top-left corner.
/// Ordinary connector text is centred at its text anchor.
fn vertex_box(cell: &Cell, style: &Style, g: &Geometry) -> bool {
    cell.role == Role::Label && g.width > 0.0 && g.height > 0.0 && style.text(Key::Shape).is_some_and(|s| !matches!(s, "label" | "text"))
}

/// A `rotation` of 0, or of a whole number of turns, is no turn (1): the label stays level, as draw.io draws it.
fn turn_of(degrees: f64) -> Option<f64> {
    (degrees.is_finite() && degrees.rem_euclid(360.0) != 0.0).then_some(degrees)
}

/// The formula both cells of an end glued to row `ix` of the shape `id` hold (`connector.add`'s).
pub fn glue_formula(id: u32, ix: u32) -> String {
    let n = u64::from(ix) + 1;
    format!("PAR(PNT(Sheet.{id}!Connections.X{n},Sheet.{id}!Connections.Y{n}))")
}

/// A `Connect` row of an end: the connector `from`, `FromPart` 9 for the begin and 12 for the end, and the shape and its row, or the whole shape (`ToPart` 3).
fn connect_row(from: u32, begin: bool, glue: Glue) -> Option<Connect> {
    let (to_sheet, to_cell, to_part) = match glue {
        Glue::Free => return None,
        Glue::Whole(id) => (id, "PinX".to_owned(), 3),
        Glue::Point(id, ix) => (id, format!("Connections.X{}", u64::from(ix) + 1), TO_PART_BASE.saturating_add(ix)),
    };
    Some(Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(if begin { "BeginX" } else { "EndX" })),
        from_part: Some(if begin { 9 } else { 12 }),
        to_sheet,
        to_cell: Some(Arc::from(to_cell)),
        to_part: Some(to_part),
        raw: RawAttrs::new(),
        ext: Default::default(),
        derived: false,
    })
}

/// Whether a cell below a connector is a label: a shape inside it (with a relative geometry, or an absolute one) or a port.
fn is_label(role: Role) -> bool {
    matches!(role, Role::Label | Role::Shape | Role::Port)
}

/// Whether a cell has a text: a label that is not empty (an empty one is the same as none).
fn has_text(cell: &Cell) -> bool {
    cell.label.as_deref().is_some_and(|l| !l.is_empty())
}

/// Whether a label cell's own style puts a border round its label, which makes it a box. A connector's text has no box, so such a cell is never taken as it.
/// Read from the style's text, so that the style is not counted a second time among those the cells have.
fn has_border(cell: &Cell) -> bool {
    let mut pieces = cell.style.split(';').filter_map(|piece| piece.split_once('='));
    pieces.rfind(|(key, _)| *key == "labelBorderColor").is_some_and(|(_, value)| !value.is_empty() && value != "none")
}

/// The colour behind the text of a connector's label: `labelBackgroundColor=default` is white when `defaultLabelBackgroundColor` is `page`, else nothing (the model does not
/// cut the line behind a text, so the background stands for it); another colour is itself.
fn label_background(style: &Style, paints: &Paints) -> Option<Colour> {
    match style.get(Key::LabelBackgroundColor) {
        Some(StyleValue::Colour(Spec::Default)) => (style.text(Key::DefaultLabelBackgroundColor) == Some("page")).then_some(Colour::WHITE),
        Some(StyleValue::Colour(_)) => paints.label_background,
        _ => None,
    }
}

/// `base` plus `inches`, as a formula text (a sum, or a difference for a negative number); `base` alone for 0.
fn plus(base: &str, inches: f64) -> String {
    let v = round9(inches);
    if v == 0.0 {
        base.to_owned()
    } else if v < 0.0 {
        format!("{base}-{}", DocValue::number9(-v).text())
    } else {
        format!("{base}+{}", DocValue::number9(v).text())
    }
}

/// The text of a number as a formula's argument.
fn arg(n: f64) -> String {
    DocValue::number9(n).text().to_owned()
}

/// The geometry of a label cell, or an empty one.
fn geometry_of(cell: &Cell) -> Geometry {
    cell.geometry.as_deref().cloned().unwrap_or_default()
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/mxfile/src/model/connectors/edges/kani_proofs.rs"]
mod kani_proofs;
