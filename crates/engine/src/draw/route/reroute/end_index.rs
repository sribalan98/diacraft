//! What the crossing tests and the routings of one call share: where each end of the connectors the call tries is glued, from **one pass over the page's `Connect` rows** (the first row on either cell of an end, as `end_connect` reads it for each end, which would be a pass of its own: two for each connector routed), the shapes those rows name found with the rest of the edit's shapes (`Located`, never a search of the page each), and the connection points of each glued shape **read once for the call** ([`GluedPoints`], within [`MAX_CROSSING_POINT_ROWS`] rows for all of them).

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{ToRoute, note_connect_read};
use crate::draw::Problem;
use crate::draw::connectors::{EndFacts, TO_PART_BASE};
use crate::draw::glue::{WHOLE_SHAPE, exit_at_among, point_way};
use crate::draw::hand::{self, Followed, MAX_HAND_POINTS, base_route_within, follow_ends};
use crate::draw::read::{GluedPoints, Reader};
use crate::draw::route::P;
use crate::draw::route_clear;
use crate::draw::scan::Located;
use crate::draw::settle::has_error;
use crate::draw::style::{PathStyle, path_style};

/// The most rows of a fixed route the crossing test reads: 16 times the most points a hand edit gives a route ([`MAX_HAND_POINTS`]), room for line jumps
/// on its legs. A route of more rows is no route a person or DiaCraft drew: it is not read, and is held not to cross.
pub const MAX_CROSSING_ROWS: usize = 16 * MAX_HAND_POINTS;

/// The most rows of `Connection` sections the crossing tests and the routings of one call read, over the shapes the ends are glued to, each shape once (and as many
/// for the placing of the ends calc cannot work out, `glue.rs`): 256 shapes of the [`crate::snap::MAX_CONNECTION_ROWS`] rows a snap reads of one, or 16,384 rectangles of
/// four points, or one shape of 65,536 points.
pub(crate) const MAX_CROSSING_POINT_ROWS: usize = 256 * crate::snap::MAX_CONNECTION_ROWS;

/// How far two routes' corners may differ and be the same route: a millionth of a drawing unit (the rows are written to nine places and carried through the connector's turn).
pub(in crate::draw) const SAME_ROUTE: f64 = 1.0e-6;

/// Where an end of a connector is glued: the shape and the `ToPart` of its `Connect` row.
#[derive(Clone, Copy, Debug)]
struct Glued {
    to: u32,
    part: Option<u32>,
}

/// What the crossing tests and the routings of one call share: where each end of the connectors the call
/// tries is glued, from **one pass over the page's `Connect` rows** (the first row on either cell of an end, as `end_connect` reads it for each end, which would be a pass of
/// its own: two for each connector routed), the shapes those rows name found with the rest of the edit's shapes (`Located`, never a search of the page each), and the
/// connection points of each glued shape **read once for the call** ([`GluedPoints`], within [`MAX_CROSSING_POINT_ROWS`] rows for all of them).
#[derive(Debug)]
pub(crate) struct EndIndex {
    ends: HashMap<u32, [Option<Glued>; 2]>,
    points: GluedPoints,
}

/// What the try of a connector comes to ([`EndIndex::fate`]).
#[derive(Debug, PartialEq)]
pub(crate) enum Fate {
    /// Its rows stay as they are.
    Stays,
    /// Its route is followed square: these are its corners on the page, which are written in the connector's frame (`connectors::plan_squared`).
    Square(FixedMove),
    /// A new route by the connector's style (rules 1 to 7).
    Route,
}

/// The new route and the remaining work after the endpoint formulas have been evaluated.
#[derive(Debug, PartialEq)]
pub(crate) struct FixedMove {
    pub route: Followed,
    pub same_rows: bool,
    pub bend_fraction: Option<f64>,
}

impl EndIndex {
    /// The shapes connector `id` is glued to, begin then end.
    pub(in crate::draw) fn targets(&self, id: u32) -> [Option<u32>; 2] {
        self.ends.get(&id).copied().unwrap_or_default().map(|end| end.map(|glued| glued.to))
    }

    /// Whether the ends of connector `id`, whose sheet is `sheet`, could not be worked out: a cell of its frame holds an error, or an end that a `Connect` row glues holds
    /// one. An end with no row is glued to nothing, so its error does not count and the connector stands where its saved values put it: a drawing saved with the point
    /// an end was glued to deleted is edited as any other.
    pub(crate) fn unworked(&self, reader: &Reader<'_>, sheet: &SheetRef, id: u32) -> bool {
        let [begin, end] = self.targets(id);
        let glued = [(begin, ["BeginX", "BeginY"]), (end, ["EndX", "EndY"])];
        glued
            .iter()
            .filter(|(to, _)| to.is_some())
            .flat_map(|(_, cells)| cells)
            .chain(&["PinX", "Width", "Angle"])
            .any(|name| has_error(reader, sheet, name))
    }

    /// The glue of connectors `ids` of page `page`, and the shapes it names looked up in `located` (one walk of the page for those not looked up yet).
    pub(crate) fn new(doc: &Document, page: u32, ids: &HashSet<u32>, located: &mut Located) -> Result<EndIndex, Problem> {
        let mut ends: HashMap<u32, [Option<Glued>; 2]> = HashMap::new();
        if let Some(p) = doc.page(page).filter(|_| !ids.is_empty()) {
            for c in p.connects.iter() {
                note_connect_read();
                if !ids.contains(&c.from_sheet) {
                    continue;
                }
                let end = match c.from_cell.as_deref() {
                    Some("BeginX" | "BeginY") => 0,
                    Some("EndX" | "EndY") => 1,
                    _ => continue,
                };
                if let Some(slot @ None) = ends.entry(c.from_sheet).or_default().get_mut(end) {
                    *slot = Some(Glued { to: c.to_sheet, part: c.to_part });
                }
            }
        }
        let shapes: Vec<u32> = ends.values().flatten().flatten().map(|glued| glued.to).collect();
        located.find(doc, page, shapes)?;
        Ok(EndIndex { ends, points: GluedPoints::new(MAX_CROSSING_POINT_ROWS) })
    }

    /// Whether the route of connector `id` as it is now passes through a shape the connector is glued to: a leg goes into the box of the shape at an
    /// end, the legs on the boxes themselves held as [`route_clear::crosses`] holds them. A connector with no path of lines has no leg to cross, and one whose route has
    /// more than [`MAX_CROSSING_ROWS`] rows is held not to cross, unread.
    pub(crate) fn crosses(&mut self, reader: &Reader<'_>, located: &Located, id: u32) -> bool {
        let Some(at) = located.get(&id) else { return false };
        let sheet = SheetRef::Shape(at.clone());
        let Ok(Some(points)) = base_route_within(reader, &sheet, &reader.pose(&sheet), MAX_CROSSING_ROWS) else { return false };
        self.crosses_route(reader, located, at, id, &points)
    }

    /// [`EndIndex::crosses`] for the route `points` (corners on the page, begin first) instead of the rows the connector holds: the route a fixed connector is followed to,
    /// whose ends are where the recalculation put them, is tested before its rows are written.
    pub(crate) fn crosses_route(&mut self, reader: &Reader<'_>, located: &Located, at: &ShapeRef, id: u32, points: &[P]) -> bool {
        let sheet = SheetRef::Shape(at.clone());
        let (begin, end) =
            ((reader.number(&sheet, "BeginX"), reader.number(&sheet, "BeginY")), (reader.number(&sheet, "EndX"), reader.number(&sheet, "EndY")));
        let (from, to) = self.end_facts(reader, located, at, id, begin, end);
        route_clear::crosses(points, begin, from.dir, end, to.dir, from.quad.as_ref(), to.quad.as_ref())
    }

    /// What the try of connector `next` comes to. `old` reads the document as the command found it. A connector to route again (neither tested nor
    /// followed) is routed. A fixed route whose ends moved is **followed square**, unless it is set to reroute as needed or on crossover and the route it is followed to is folded
    /// or has a leg through a shape the connector is glued to: it is then routed again by its style, keeping its setting. One that cannot be followed (no end moved, both moved by
    /// one vector, a route that was not read) is only tested if it is set to be. `extra_points_left` is what is left to the edit of
    /// [`hand::MAX_EXTRA_POINTS`].
    pub(crate) fn fate(&mut self, reader: &Reader<'_>, located: &Located, old: &Reader<'_>, next: &ToRoute, extra_points_left: &mut usize) -> Fate {
        let Some(at) = located.get(&next.id) else { return Fate::Stays };
        if !next.check && next.was.is_none() {
            return Fate::Route;
        }
        match next.was.as_ref().and_then(|was| follow(reader, old, was, at, extra_points_left)) {
            Some(moved) if next.check && (moved.route.folded || self.crosses_route(reader, located, at, next.id, &moved.route.points)) => Fate::Route,
            Some(moved) => Fate::Square(moved),
            None if next.check && self.crosses(reader, located, next.id) => Fate::Route,
            None => Fate::Stays,
        }
    }

    /// What a route needs to know of the two ends of connector `id` (at `connector`), whose begin is at `begin` and end at `end`: the way each leaves and the box of the
    /// shape it is glued to (rule 7), from the glue read and the points read once.
    pub(crate) fn end_facts(
        &mut self,
        reader: &Reader<'_>,
        located: &Located,
        connector: &ShapeRef,
        id: u32,
        begin: P,
        end: P,
    ) -> (EndFacts, EndFacts) {
        let [first, last] = self.ends.get(&id).copied().unwrap_or_default();
        (self.facts(reader, located, connector, first, begin, end), self.facts(reader, located, connector, last, end, begin))
    }

    /// What the test or the route needs of an end at `at`, the other end being at `other`: the direction of the connection point it is glued to, through the shape's
    /// turns, flips and groups and snapped to an axis, and whether that point faces no way and stands on its box; an end glued to the whole of a shape (`ToPart` 3)
    /// leaves by the point of the shape it is at ([`exit_at_among`]), and is not glued to a point; and the box of the shape it is glued to, in the frame of the
    /// connector's parent.
    fn facts(&mut self, reader: &Reader<'_>, located: &Located, connector: &ShapeRef, glued: Option<Glued>, at: P, other: P) -> EndFacts {
        let none = EndFacts { dir: None, outline_point: false, quad: None, whole: false };
        let Some(glued) = glued else { return none };
        let Some(target) = located.get(&glued.to) else { return none };
        let (dir, outline_point) = match glued.part {
            Some(part) if part >= TO_PART_BASE => {
                let index = part - TO_PART_BASE;
                let points = self.points.points(reader, glued.to, target);
                let way = points.iter().find(|p| p.index == index).and_then(|p| point_way(reader, target, p, other));
                (way.map(|w| w.dir), way.is_some_and(|w| w.from_outline))
            }
            Some(WHOLE_SHAPE) => (exit_at_among(reader, target, self.points.points(reader, glued.to, target), at, other), false),
            _ => (None, false),
        };
        let quad = reader.corners(target).map(|corner| reader.point_from_page(connector, corner));
        EndFacts { dir, outline_point, quad: Some(quad), whole: glued.part == Some(WHOLE_SHAPE) }
    }
}

/// The route connector `at` had in `old` (the document as the command found it, where it was at `was`), **followed square** to where its ends are now: `None`
/// when both ends moved by one vector (the route goes with them, as its rows in the connector's frame already do), when imported rows already give the
/// followed route (a route of one leg whose last row is `Width*1`, as a file's is: its rows run from the begin to the end however they move, and its formulas stay as they are) and
/// when the route it had is not a path read from at most [`MAX_CROSSING_ROWS`] rows (a curve that is not, a route of more), or has more points past [`MAX_HAND_POINTS`] than are left in
/// `extra_points_left`.
fn follow(reader: &Reader<'_>, old: &Reader<'_>, was: &ShapeRef, at: &ShapeRef, extra_points_left: &mut usize) -> Option<FixedMove> {
    let (sheet, old_sheet) = (SheetRef::Shape(at.clone()), SheetRef::Shape(was.clone()));
    let old_pose = old.pose(&old_sheet);
    let mut route = match base_route_within(old, &old_sheet, &old_pose, MAX_CROSSING_ROWS) {
        Ok(Some(route)) => route,
        Ok(None) if matches!(at.owner, diacraft_doc::Owner::Page(page) if path_style(reader, page, &sheet) == PathStyle::Curved) => {
            crate::draw::connectors::curved_route(old, &old_sheet, &old_pose)?
        }
        Ok(None) => return None,
        Err(_) => return None,
    };
    let native = crate::draw::label::native_text(reader, at, &sheet);
    let hand_bend = native && matches!(at.owner, diacraft_doc::Owner::Page(page) if path_style(reader, page, &sheet) == PathStyle::RightAngle);
    let (begin, end) =
        ((reader.number(&sheet, "BeginX"), reader.number(&sheet, "BeginY")), (reader.number(&sheet, "EndX"), reader.number(&sheet, "EndY")));
    // A genuinely single fixed leg stays one leg, even when its style is right-angle.
    if hand_bend
        && route.len() == 2
        && let Some(fraction) = hand::bend_fraction(old, was)
    {
        hand::restore_bend(&mut route, fraction);
    }
    *extra_points_left = extra_points_left.checked_sub(route.len().saturating_sub(MAX_HAND_POINTS))?;
    let followed = follow_ends(&route, begin, end).filter(|followed| !followed.carried)?;
    // The rows as they are now, in the frame the recalculation gave the connector: if they are the followed route already, nothing is written.
    let now = base_route_within(reader, &sheet, &reader.pose(&sheet), MAX_CROSSING_ROWS).ok().flatten();
    let same = now.is_some_and(|now| {
        now.len() == followed.points.len()
            && now.iter().zip(&followed.points).all(|(a, b)| (a.0 - b.0).abs() < SAME_ROUTE && (a.1 - b.1).abs() < SAME_ROUTE)
    });
    if same && !native {
        return None;
    }
    let bend_fraction = if hand_bend { hand::collapsed_fraction(&route, &followed.points) } else { None };
    Some(FixedMove { route: followed, same_rows: same, bend_fraction })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/reroute/end_index/tests.rs"]
mod tests;
