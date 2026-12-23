//! The first pass over a page's cells: every cell below a layer, once, parents first and in drawing order, by an explicit stack and no recursion. It gives each
//! cell that will be a shape its **id** (from 1, in drawing order across the page and its groups; a connector and a connector's label take theirs here too, so that the ids of the
//! shapes do not move the day they are made), its style, its colours against its parent's, its **box on the page** (the box of the cells' walk, with a collapsed container's expanded
//! box and the move it makes in its children), its rotation, the group whose frame it is in and the layer it is on, and it takes in the extent of the drawing for the
//! tiles of the page.
//!
//! Each cell visited is charged to the read's work before it is looked at ([`Unit::ModelCells`]), the waypoints of a connector as items before they are taken in, and what the
//! vectors of a page hold is reserved without aborting: a page that cannot be given its room is refused in words.

use std::collections::HashMap;
use std::sync::Arc;

use super::fronts::{Front, Named};
use crate::error::DrawioError;
use crate::model::Builder;
use crate::model::drawing::pages::Bounds;
use crate::read::cells::{Cell, CellId, Graph, Role};
use crate::read::geom::{Pt, Rect, clamp_px};
use crate::report::{Reading, Unit};
use crate::style::{CellKind, Paints, Parent, Style};

const NO_PLACE: Place = Place {
    rect: Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 },
    rotation: 0.0,
    id: 0,
    group: 0,
    layer: 0,
    hidden: false,
    frame: Pt { x: 0.0, y: 0.0 },
};

/// Where a cell is: what the second pass builds a shape from.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct Place {
    /// The cell's box on the page, in px (a connector, a label and a layer have none).
    pub(in crate::model) rect: Rect,
    /// `rotation`, degrees clockwise.
    pub(in crate::model) rotation: f64,
    /// The shape's `ID`: from 1, in drawing order. 0 for a cell that is no shape.
    pub(in crate::model) id: u32,
    /// The group whose frame the shape is measured in: its cell's index plus one, or 0 for the page.
    pub(in crate::model) group: u32,
    /// The row of the layer the shape is on, from 0.
    pub(in crate::model) layer: u32,
    /// The cell is hidden by its own `visible="0"` or by a hidden ancestor, unless it is a child of a container that opened expanded.
    pub(in crate::model) hidden: bool,
    /// Where the origin of a connector's own geometry is on the page, with the move of a container that opened expanded (its waypoints and free ends are measured from it); the page's
    /// origin for any other cell.
    pub(in crate::model) frame: Pt,
}

/// What the first pass found.
pub(in crate::model) struct Walk {
    /// The cells it visited, parents first, in drawing order.
    pub(in crate::model) order: Vec<CellId>,
    /// Each cell's place, by index.
    pub(in crate::model) places: Vec<Place>,
    /// Each shape's resolved style, by index (the layers' are the layers' own).
    pub(in crate::model) styles: Vec<Option<Arc<Style>>>,
    /// Each shape's colours, by index.
    pub(in crate::model) paints: Vec<Paints>,
    /// The extent of the drawing.
    pub(in crate::model) bounds: Bounds,
    /// How many ids were given: the last one.
    pub(in crate::model) ids: u32,
    /// The connectors that are the page's own (not below another connector), in drawing order: the connector pass makes them.
    pub(in crate::model) connectors: Vec<CellId>,
    /// The front cell of each group that has one, by the group's index. It is no shape, and the walk leaves it out.
    pub(in crate::model) fronts: HashMap<usize, Front>,
}

/// A cell waiting on the stack, with what its parent hands it.
#[derive(Clone, Copy)]
struct Entry {
    cell: CellId,
    /// How far the cell's parent was moved when it opened expanded: added to the cell's own place.
    shift: Pt,
    /// The group whose frame the cell is in (an index plus one), 0 for the page.
    group: u32,
    layer: u32,
    /// The parent is a collapsed container: the cell is shown.
    shown: bool,
    /// The parent is hidden: the cell is hidden with it.
    hidden: bool,
    /// The cell is below a connector (a label, or whatever is inside one): the connector pass makes it (or leaves it out and counts it), and this walk only gives it
    /// its id.
    edge: bool,
}

impl Builder {
    /// The colours of `cell` against its parent's: a layer's children and a cell with no resolved parent have `default` for the keywords that name the parent.
    pub(in crate::model) fn paints_of(graph: &Graph, cell: &Cell, style: &Style, paints: &[Paints]) -> Paints {
        let parent = cell.parent.and_then(|p| graph.cell(p).map(|c| (p, c)));
        match parent {
            Some((p, c)) if matches!(c.role, Role::Shape | Role::Port | Role::Neither) => match paints.get(p.index()) {
                Some(above) => style.paints(Parent::Cell(above)),
                None => style.paints(Parent::Layer),
            },
            _ => style.paints(Parent::Layer),
        }
    }

    /// The first pass over a page: ids, styles, boxes and the extent, charging each cell.
    pub(in crate::model) fn walk(&mut self, reading: &mut Reading<'_>, graph: &Graph, rows: &[u32]) -> Result<Walk, DrawioError> {
        let n = graph.len();
        let mut walk = Walk {
            order: Vec::new(),
            places: filled(n, NO_PLACE)?,
            styles: filled(n, None)?,
            paints: filled(n, Paints::default())?,
            bounds: Bounds::new(),
            ids: 0,
            connectors: Vec::new(),
            fronts: HashMap::new(),
        };
        let mut named = Named::default();
        walk.order.try_reserve(n).map_err(|_| DrawioError::out_of_memory())?;
        let mut stack: Vec<Entry> = Vec::new();
        for (at, id) in graph.layers().iter().enumerate().rev() {
            stack.push(Entry {
                cell: *id,
                shift: Pt::default(),
                group: 0,
                layer: rows.get(at).copied().unwrap_or_default(),
                shown: false,
                hidden: false,
                edge: false,
            });
        }
        while let Some(entry) = stack.pop() {
            reading.charge(Unit::ModelCells, 1)?;
            let Some(cell) = graph.cell(entry.cell) else { continue };
            let i = entry.cell.index();
            let hidden = hidden_within(&entry, cell);
            let (group, shift) = match cell.role {
                Role::Root | Role::Dropped => continue,
                Role::Layer => (entry.group, entry.shift),
                Role::Shape | Role::Port if entry.edge => {
                    visit_edge(reading, cell, i, &entry, &mut walk)?;
                    (0, entry.shift)
                }
                Role::Shape | Role::Port => self.visit_shape(reading, graph, cell, i, &entry, &mut walk)?,
                Role::Neither => (entry.group, self.visit_neither(reading, graph, cell, i, &entry, &mut walk)?),
                Role::Connector | Role::Label => {
                    visit_edge(reading, cell, i, &entry, &mut walk)?;
                    (0, entry.shift)
                }
            };
            walk.order.push(entry.cell);
            let edge = entry.edge || matches!(cell.role, Role::Connector | Role::Label);
            let shown = cell.collapsed && matches!(cell.role, Role::Shape);
            let shape = matches!(cell.role, Role::Shape | Role::Port) && !edge;
            let front = if shape { self.take_front(reading, graph, entry.cell, &mut walk, &mut named)? } else { None };
            for child in graph.children(entry.cell).iter().rev().filter(|child| Some(**child) != front) {
                stack.push(Entry { cell: *child, shift, group, layer: entry.layer, shown, hidden, edge });
            }
        }
        Ok(walk)
    }

    /// The front cell of the shape of cell `id`, if it has one: the style its connectors and its outline are read with becomes the one the front cell gives it, while its
    /// members keep naming its own colours.
    fn take_front(
        &mut self,
        reading: &mut Reading<'_>,
        graph: &Graph,
        id: CellId,
        walk: &mut Walk,
        named: &mut Named,
    ) -> Result<Option<CellId>, DrawioError> {
        let i = id.index();
        let (Some(cell), Some(Some(own)), Some(paints)) = (graph.cell(id), walk.styles.get(i), walk.paints.get(i)) else { return Ok(None) };
        let Some((front, style)) = self.front_of(reading, graph, id, (own, paints), named)? else { return Ok(None) };
        let paints = Self::paints_of(graph, cell, &style, &walk.paints);
        walk.fronts.insert(i, Front { cell: front, paints });
        if let Some(slot) = walk.styles.get_mut(i) {
            *slot = Some(style);
        }
        Ok(Some(front))
    }

    /// A shape or a port: its style and colours, its box, its place among the ids; says the group its children are in and how far it moved them.
    fn visit_shape(
        &mut self,
        reading: &mut Reading<'_>,
        graph: &Graph,
        cell: &Cell,
        i: usize,
        e: &Entry,
        walk: &mut Walk,
    ) -> Result<(u32, Pt), DrawioError> {
        let style = self.styles.resolve(Some(&cell.style), CellKind::Shape, reading)?;
        let paints = Self::paints_of(graph, cell, &style, &walk.paints);
        let (rect, child_shift) = effective(cell, e.shift);
        walk.ids = walk.ids.saturating_add(1);
        let place =
            Place { rect, rotation: style.rotation(), id: walk.ids, group: e.group, layer: e.layer, hidden: hidden_within(e, cell), ..NO_PLACE };
        walk.bounds.turned(rect, place.rotation);
        if let Some(slot) = walk.places.get_mut(i) {
            *slot = place;
        }
        if let Some(slot) = walk.paints.get_mut(i) {
            *slot = paints;
        }
        if let Some(slot) = walk.styles.get_mut(i) {
            *slot = Some(style);
        }
        if cell.collapsed {
            self.note_expanded(reading, cell);
        }
        Ok((u32::try_from(i).unwrap_or(u32::MAX).saturating_add(1), child_shift))
    }

    /// A cell that is neither vertex nor edge: drawn as nothing, its children walked as if it were a group, so they are in the frame its own parent's are. It still has a style
    /// whose colours its children's keywords name.
    fn visit_neither(
        &mut self,
        reading: &mut Reading<'_>,
        graph: &Graph,
        cell: &Cell,
        i: usize,
        e: &Entry,
        walk: &mut Walk,
    ) -> Result<Pt, DrawioError> {
        let style = self.styles.resolve(Some(&cell.style), CellKind::Shape, reading)?;
        let paints = Self::paints_of(graph, cell, &style, &walk.paints);
        if let Some(slot) = walk.paints.get_mut(i) {
            *slot = paints;
        }
        Ok(e.shift)
    }
}

/// A connector or the label of one: its id, taken now so that the shapes' do not move when the connector is made, and what of it is in the extent of the drawing: its waypoints
/// and its free ends.
fn visit_edge(reading: &mut Reading<'_>, cell: &Cell, i: usize, e: &Entry, walk: &mut Walk) -> Result<(), DrawioError> {
    walk.ids = walk.ids.saturating_add(1);
    let frame = moved(cell.frame, e.shift);
    let own = cell.role == Role::Connector && !e.edge;
    let place = Place { id: walk.ids, group: if own { e.group } else { 0 }, layer: e.layer, hidden: hidden_within(e, cell), frame, ..NO_PLACE };
    if let Some(slot) = walk.places.get_mut(i) {
        *slot = place;
    }
    if cell.role != Role::Connector {
        return Ok(());
    }
    if own {
        walk.connectors.push(e.cell);
    }
    let Some(g) = cell.geometry.as_deref() else { return Ok(()) };
    let points = g.points.len().saturating_add(usize::from(g.source_point.is_some())).saturating_add(usize::from(g.target_point.is_some()));
    reading.charge(Unit::ModelItems, u64::try_from(points).unwrap_or(u64::MAX))?;
    let frame = moved(cell.frame, e.shift);
    for p in g.points.iter().chain(g.source_point.iter()).chain(g.target_point.iter()) {
        walk.bounds.point(moved(Pt { x: frame.x + p.x, y: frame.y + p.y }, Pt::default()));
    }
    Ok(())
}

/// Whether `cell` is hidden by its own `visible="0"` or its parent's, unless it is a child of a container that opened expanded; a layer's own visibility is its row's.
fn hidden_within(entry: &Entry, cell: &Cell) -> bool {
    match cell.role {
        Role::Root | Role::Dropped | Role::Layer => entry.hidden,
        _ => entry.hidden || (!cell.visible && !entry.shown),
    }
}

/// A vector of `n` copies of `value`, with its room reserved so that no allocation aborts.
pub(in crate::model) fn filled<T: Clone>(n: usize, value: T) -> Result<Vec<T>, DrawioError> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| DrawioError::out_of_memory())?;
    v.resize(n, value);
    Ok(v)
}

/// A point moved by `shift`, held within the cap of a coordinate: a sum that passes it is the cap.
fn moved(p: Pt, shift: Pt) -> Pt {
    Pt { x: clamp_px(p.x + shift.x), y: clamp_px(p.y + shift.y) }
}

/// The box of a cell on the page with its parent's move taken in, and, for a collapsed container with an alternate box, the box it opens in and how far that moved its origin.
fn effective(cell: &Cell, shift: Pt) -> (Rect, Pt) {
    let own = cell.rect.unwrap_or(Rect { x: cell.frame.x, y: cell.frame.y, width: 0.0, height: 0.0 });
    let at = moved(own.origin(), shift);
    let plain = Rect { x: at.x, y: at.y, width: own.width, height: own.height };
    let alternate = cell.geometry.as_deref().and_then(|g| g.alternate_bounds).filter(|_| cell.collapsed && cell.role == Role::Shape);
    let Some(alt) = alternate else { return (plain, shift) };
    let corner = moved(cell.frame, shift);
    let origin = Pt { x: clamp_px(corner.x + alt.x), y: clamp_px(corner.y + alt.y) };
    let rect = Rect { x: origin.x, y: origin.y, width: alt.width, height: alt.height };
    (rect, Pt { x: clamp_px(shift.x + origin.x - at.x), y: clamp_px(shift.y + origin.y - at.y) })
}
