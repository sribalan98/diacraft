//! The ends of a connector (S-R30, S-R31): where each end is, and its glue.
//!
//! * **Floating** (the style names no point): of a straight or a curved connector, where the line from the shape's centre toward the next point of the route crosses
//!   its outline ([`perimeter`]); of a right-angle one, where draw.io's bends put it ([`right_angle`]). Glued to the whole shape (`ToPart` 3), so that the engine places
//!   it by its own rule when the shape moves.
//! * **Fixed** (`exitX` and `exitY`, or `entryX` and `entryY`): that point of the box plus `Dx` and `Dy` px, moved to the outline when the perimeter is on, glued
//!   by point glue to the `Connection` row there or to one the reader adds ([`points`](super::points)). **Constrained** ([`sides`]): a floating end of a connector
//!   that reads a `portConstraint`, on the side draw.io takes, by point glue, so that it stays on that side when the shape moves.
//! * **On another connector** ([`onto`](super::onto)), placed before these. **Free**: at its own point, with no glue. An end that names no shape is
//!   free at its point, the nearest waypoint, the other end or the page's origin, and is counted in `drawio_end_unresolved`.

mod conn;
mod placing;
mod right_angle;
mod sides;
mod tgt;
mod which;

use crate::model::Builder;
pub(in crate::model) use conn::Conn;
use placing::Placing;
use right_angle::RightAngle;
use sides::Other;
use std::collections::hash_map::Entry;
use tgt::Tgt;
pub(in crate::model) use which::Which;

use super::edges::Page;
use super::perimeter::{self, Xf};
use super::points::{Cp, Grid, outward};
use super::route::{self, Axis};
use crate::error::DrawioError;
use crate::model::figures::outlines::Family;
use crate::model::figures::stencil;
use crate::model::passes::shapes::{Turned, figure_of};
use crate::model::passes::walk::Walk;
use crate::read::cells::{CellId, Graph, Link, Role};
use crate::read::geom::{Pt, clamp_px};
use crate::report::{Reading, Unit};
use crate::style::{Key, Style};

const NORTH: u8 = 1;
const SOUTH: u8 = 2;
const EAST: u8 = 4;
const WEST: u8 = 8;

/// The longest value of a port constraint that is looked at, in characters.
const MOST_CONSTRAINT_CHARS: usize = 256;

const BOTH: [Which; 2] = [Which::Source, Which::Target];

/// What an end is attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Glue {
    /// Nothing: plain values.
    Free,
    /// The whole of the shape with this `ID`.
    Whole(u32),
    /// Row `IX` of the shape's `Connection` section: the shape's `ID` and the row.
    Point(u32, u32),
}

/// An end, placed.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct End {
    /// Where it is on the page, in px.
    pub(in crate::model) at: Pt,
    pub(in crate::model) glue: Glue,
    /// The axis the route leaves along (a source) or arrives along (a target) when the end is fixed on a side: the axis of that side's normal.
    pub(in crate::model) axis: Option<Axis>,
    /// Whether the end has a place of the file's: false for an unresolved end that has no point, which has the place a guess gives it.
    pub(in crate::model) placed: bool,
}

/// The two ends of a connector, and which of them name no shape and hold no place of their own.
pub(in crate::model) struct Resolved {
    pub(in crate::model) ends: [End; 2],
    pub(in crate::model) unresolved: [bool; 2],
    /// The bends that are the route of an elbow connector with waypoints, in their place; `None` for every other, whose route runs through its waypoints.
    bends: Option<Vec<Pt>>,
}

/// The place `exitX` and `exitY` (or `entryX` and `entryY`) name.
#[derive(Clone, Copy, Debug)]
struct Fixed {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    perimeter: bool,
}

/// What a connector's cells say about one end.
struct Spec<'a> {
    tgt: Option<Tgt<'a>>,
    fixed: Option<Fixed>,
    /// The sides of the page the end may use, as bits of [`port_sides`]; 0 for any, and for a connector that reads none.
    sides: u8,
    /// The side of the parent's box a port is on, when an entity-relation end names a shape placed by shares of it.
    port_half: Option<u8>,
    /// The end's own point, on the page.
    point: Option<Pt>,
    unresolved: bool,
}

/// What the ends of a connector are placed against: the page's cells and what the first pass made of them.
pub(in crate::model) struct Ctx<'a> {
    pub(in crate::model) graph: &'a Graph,
    pub(in crate::model) walk: &'a Walk,
}

impl Resolved {
    /// The points the route runs through between the two ends: the bends of an elbow connector with waypoints, else the waypoints `mids`.
    pub(in crate::model) fn way<'a>(&'a self, mids: &'a [Pt]) -> &'a [Pt] {
        self.bends.as_deref().unwrap_or(mids)
    }
}

impl Page {
    /// Whether the cell is a group: whether any child of it is a shape, a port or a connector, or a cell that is neither and holds one (such a cell hands its own to its parent). Each shape's
    /// children are looked at once, whatever number of connectors ask; the cells looked at are charged.
    pub(in crate::model) fn is_group(&mut self, reading: &mut Reading<'_>, graph: &Graph, cid: CellId) -> Result<bool, DrawioError> {
        if let Some(known) = self.groups.get(&cid.index()) {
            return Ok(*known);
        }
        let mut found = false;
        let mut stack = vec![cid];
        'scan: while let Some(top) = stack.pop() {
            for child in graph.children(top) {
                reading.charge(Unit::ModelCells, 1)?;
                match graph.cell(*child).map(|c| c.role) {
                    Some(Role::Shape | Role::Port | Role::Connector) => {
                        found = true;
                        break 'scan;
                    }
                    Some(Role::Neither) => stack.push(*child),
                    _ => {}
                }
            }
        }
        self.groups.insert(cid.index(), found);
        Ok(found)
    }
}

impl Builder {
    /// The shape that cell `cid` is, for an end to name: `None` for a cell that is no shape (a layer, a connector, a label, a cell with neither flag, one left out).
    fn target<'a>(reading: &mut Reading<'_>, page: &mut Page, cx: &Ctx<'a>, cid: CellId) -> Result<Option<Tgt<'a>>, DrawioError> {
        let Some(cell) = cx.graph.cell(cid) else { return Ok(None) };
        if !matches!(cell.role, Role::Shape | Role::Port) {
            return Ok(None);
        }
        let i = cid.index();
        let (Some(place), Some(Some(style))) = (cx.walk.places.get(i), cx.walk.styles.get(i)) else { return Ok(None) };
        let group = page.is_group(reading, cx.graph, cid)?;
        let style: &Style = style;
        let flip = if group { (false, false) } else { (style.flag(Key::FlipH), style.flag(Key::FlipV)) };
        let box_xf = Xf { centre: place.rect.centre(), w: place.rect.width, h: place.rect.height, rotation: place.rotation, flip };
        // An annotation turned by `direction` has its points where draw.io turns them to: in the frame it is drawn in, turned, with the flips changed about.
        let turned = Turned::of(style, group);
        let xf = match turned {
            Some(turned) => {
                let (w, h) = turned.size((place.rect.width, place.rect.height));
                Xf { w, h, rotation: place.rotation + turned.degrees(), flip: turned.flips(flip), ..box_xf }
            }
            None => box_xf,
        };
        // A library shape drawn as a figure has the figure's outline; any other has the one its name says.
        let family = figure_of(style, group).map_or_else(|| Family::of(style.text(Key::Shape)), |(_, family)| family);
        Ok(Some(Tgt { index: i, id: place.id, cell, style, family, group, xf, rect: place.rect }))
    }

    /// What the connector's cells say about the end `which` of a connector of `kind`.
    fn spec<'a>(
        reading: &mut Reading<'_>,
        page: &mut Page,
        cx: &Ctx<'a>,
        conn: &Conn<'_>,
        which: Which,
        kind: Option<RightAngle>,
    ) -> Result<Spec<'a>, DrawioError> {
        let (cell, style) = (conn.cell, conn.style);
        let geometry = cell.geometry.as_deref();
        let (link, own_point, keys, constraint) = match which {
            Which::Source => (
                cell.source,
                geometry.and_then(|g| g.source_point),
                (Key::ExitX, Key::ExitY, Key::ExitDx, Key::ExitDy, Key::ExitPerimeter),
                Key::SourcePortConstraint,
            ),
            Which::Target => (
                cell.target,
                geometry.and_then(|g| g.target_point),
                (Key::EntryX, Key::EntryY, Key::EntryDx, Key::EntryDy, Key::EntryPerimeter),
                Key::TargetPortConstraint,
            ),
        };
        let point = own_point.map(|p| Pt { x: clamp_px(conn.frame.x + p.x), y: clamp_px(conn.frame.y + p.y) });
        let tgt = match link {
            Link::Cell(cid) => Self::target(reading, page, cx, cid)?,
            Link::None | Link::Missing => None,
        };
        let Some(tgt) = tgt else {
            // No shape: free at its point; an end that names a cell or a missing one is unresolved, and so is one that names nothing and has no point.
            let named = !matches!(link, Link::None);
            return Ok(Spec { tgt: None, fixed: None, sides: 0, port_half: None, point, unresolved: named || point.is_none() });
        };
        let (kx, ky, kdx, kdy, kper) = keys;
        let fixed = match (style.num(kx), style.num(ky)) {
            (Some(x), Some(y)) => {
                // A flipped group has no flip cell to mirror the point with.
                let given = Cp { x, y, dx: style.num(kdx).unwrap_or(0.0), dy: style.num(kdy).unwrap_or(0.0) };
                let Cp { x, y, dx, dy } = given.mirrored(tgt.style.group_flip(tgt.group));
                Some(Fixed { x, y, dx, dy, perimeter: style.flag(kper) })
            }
            _ => None,
        };
        let sides = kind.filter(|k| k.reads_sides()).map_or(0, |_| sides::allowed(tgt.style, style.text(constraint)));
        let port_half = kind.filter(|k| *k == RightAngle::EntityRelation).and_then(|_| sides::port_half(cx, &tgt));
        Ok(Spec { tgt: Some(tgt), fixed, sides, port_half, point, unresolved: false })
    }

    /// Glues an end at `local` of `tgt` (px in its box, y down) to the row there, or to one the reader adds: the row's place is where the end is. A shape that holds as many rows as a
    /// section can has the end glued to the whole shape at the place, and says so.
    fn glue_at(&mut self, reading: &mut Reading<'_>, page: &mut Page, tgt: &Tgt<'_>, local: Pt) -> Result<End, DrawioError> {
        let at = tgt.xf.to_page(local);
        let axis = Some(side_axis(tgt, local));
        if let Entry::Vacant(slot) = page.grids.entry(tgt.index) {
            let base = stencil::base(self, reading, tgt.style, tgt.cell.connectable)?.mirrored(tgt.style.group_flip(tgt.group));
            let text_len = tgt.style.text(Key::Points).map_or(0, str::len);
            reading.charge(Unit::StyleBytes, u64::try_from(text_len).unwrap_or(u64::MAX))?;
            reading.charge(Unit::ModelItems, u64::try_from(base.count()).unwrap_or(u64::MAX).saturating_add(1))?;
            slot.insert(Grid::new(&base, &tgt.xf));
        }
        let Some(grid) = page.grids.get_mut(&tgt.index) else { return Ok(End { at, glue: Glue::Whole(tgt.id), axis, placed: true }) };
        if let Some((ix, row_at)) = grid.find(at, reading)? {
            return Ok(End { at: row_at, glue: Glue::Point(tgt.id, ix), axis, placed: true });
        }
        if grid.has_room() {
            let ix = grid.add(local, at);
            return Ok(End { at, glue: Glue::Point(tgt.id, ix), axis, placed: true });
        }
        let label = &self.label;
        reading.note_lazy(crate::model::warn::TOO_MANY_CONNECTIONS, || crate::report::page_case(label, &tgt.cell.id));
        Ok(End { at, glue: Glue::Whole(tgt.id), axis, placed: true })
    }

    /// A fixed end: the box point with its offset, moved out to the outline when the perimeter is on, glued to its row.
    fn fixed_end(&mut self, reading: &mut Reading<'_>, page: &mut Page, tgt: &Tgt<'_>, fixed: &Fixed) -> Result<End, DrawioError> {
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX)))?;
        let (w, h) = (tgt.xf.w, tgt.xf.h);
        let point = Pt { x: clamp_px(fixed.x * w + fixed.dx), y: clamp_px(fixed.y * h + fixed.dy) };
        let local = if fixed.perimeter { perimeter::crossing(&outline, w, h, point) } else { point };
        self.glue_at(reading, page, tgt, local)
    }

    /// A floating end: where the line from the shape's centre to `toward` (a place on the page) crosses its outline.
    fn floating_point(reading: &mut Reading<'_>, tgt: &Tgt<'_>, toward: Pt) -> Result<Pt, DrawioError> {
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX)))?;
        let local = perimeter::crossing(&outline, tgt.xf.w, tgt.xf.h, tgt.xf.to_local(toward));
        Ok(tgt.xf.to_page(local))
    }

    /// The first step: the ends that are fixed, and those that are free at a point of their own, which need nothing else to be placed.
    fn place_fixed(&mut self, reading: &mut Reading<'_>, page: &mut Page, pair: &[Spec<'_>; 2], st: &mut Placing) -> Result<(), DrawioError> {
        for w in BOTH {
            let Some(spec) = pair.get(w.index()).filter(|_| st.end(w).is_none()) else { continue };
            let placed = match (&spec.tgt, &spec.fixed, spec.point) {
                (Some(tgt), Some(fixed), _) => Some(self.fixed_end(reading, page, tgt, fixed)?),
                (None, _, Some(p)) => Some(End { at: p, glue: Glue::Free, axis: None, placed: true }),
                _ => None,
            };
            let anchor = placed.map(|e| e.at).or_else(|| spec.tgt.as_ref().map(|t| t.xf.centre));
            st.set(w, placed, anchor);
        }
        Ok(())
    }

    /// The third step: the other floating ends, which aim at what the ones before them found. A loop leaves the right side: the source by its upper quarter, the target by its lower.
    fn place_floating(reading: &mut Reading<'_>, pair: &[Spec<'_>; 2], conn: &Conn<'_>, st: &mut Placing) -> Result<(), DrawioError> {
        for w in BOTH {
            let Some(spec) = pair.get(w.index()) else { continue };
            let Some(tgt) = spec.tgt.as_ref().filter(|_| st.end(w).is_none()) else { continue };
            let at = if conn.looped {
                let (c, dy) = (tgt.xf.centre, tgt.xf.h * 0.25);
                Pt { x: clamp_px(c.x + tgt.xf.w * 0.5), y: clamp_px(if w == Which::Source { c.y - dy } else { c.y + dy }) }
            } else {
                Self::floating_point(reading, tgt, st.toward(conn, w, tgt))?
            };
            let anchor = st.anchor(w);
            st.set(w, Some(End { at, glue: Glue::Whole(tgt.id), axis: None, placed: true }), anchor);
        }
        Ok(())
    }

    /// Places the two ends of the connector `conn`: see the module's rules. `given` are the ends that were placed on another connector, which the others aim at.
    /// Each end is charged to `Unit::ModelItems` before it is placed: its steps and the pieces of the outline it walks.
    pub(in crate::model) fn resolve_ends(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        cx: &Ctx<'_>,
        conn: &Conn<'_>,
        given: [Option<End>; 2],
    ) -> Result<Resolved, DrawioError> {
        let kind = RightAngle::of(conn);
        let pair = [Self::spec(reading, page, cx, conn, Which::Source, kind)?, Self::spec(reading, page, cx, conn, Which::Target, kind)?];
        let mut unresolved = [pair.first().is_some_and(|s| s.unresolved), pair.get(1).is_some_and(|s| s.unresolved)];
        let mut st = Placing::default();
        for (w, end) in BOTH.into_iter().zip(given) {
            if let Some(end) = end {
                st.set(w, Some(end), Some(end.at));
                if let Some(slot) = unresolved.get_mut(w.index()) {
                    *slot = false;
                }
            }
        }
        self.place_fixed(reading, page, &pair, &mut st)?;
        // draw.io draws no line for some loops: the floating end lies on the fixed point.
        if route::draws_nothing(conn.style, conn.same_shape(), conn.mids.len())
            && let Some(source) = st.end(Which::Source)
        {
            st.set(Which::Target, Some(source), Some(source.at));
        }
        let bends = match kind {
            Some(kind) => self.place_right_angle(reading, page, &pair, conn, kind, &mut st)?,
            None => None,
        };
        Self::place_floating(reading, &pair, conn, &mut st)?;
        // Last the ends with no place: the first waypoint or the last, else the other end's place, else the page's origin.
        for w in BOTH {
            if st.end(w).is_none() {
                let at = conn.way_ref(w).or(st.end(w.other()).map(|e| e.at)).unwrap_or_default();
                st.set(w, Some(End { at, glue: Glue::Free, axis: None, placed: false }), None);
            }
        }
        let [Some(first), Some(second)] = st.ends else { return Err(DrawioError::too_complex("A connector's ends could not be placed.")) };
        Ok(Resolved { ends: [first, second], unresolved, bends })
    }
}

/// The sides a `portConstraint` value allows (S-R30): `north`, `south`, `east` and `west` are looked for anywhere in it (at most its first 256 characters), and 0 is returned when it holds
/// none of them or all four, which is no constraint.
pub(in crate::model) fn port_sides(text: &str) -> u8 {
    let cut = text.char_indices().nth(MOST_CONSTRAINT_CHARS).map_or(text.len(), |(i, _)| i);
    let seen = text.get(..cut).unwrap_or(text);
    let mut bits = 0u8;
    for (word, bit) in [("north", NORTH), ("south", SOUTH), ("east", EAST), ("west", WEST)] {
        if seen.contains(word) {
            bits |= bit;
        }
    }
    if bits == NORTH | SOUTH | EAST | WEST { 0 } else { bits }
}

/// The side an end that is at `local` of the shape is on, as the axis of that side's normal on the page.
fn side_axis(tgt: &Tgt<'_>, local: Pt) -> Axis {
    let (dx, dy_up) = outward(local, tgt.xf.w, tgt.xf.h);
    let (px, py) = tgt.xf.dir_to_page(dx, -dy_up);
    if px.abs() >= py.abs() { Axis::Level } else { Axis::Upright }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/ends/tests.rs"]
mod tests;
