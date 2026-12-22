//! The second try of a connector on the page: its way past the other shapes, when the path its two ends give meets one.
//!
//! The first path is made from the ends alone (`route.rs`, `route_clear.rs`) and stays when it is clear, so a connector with nothing in its way is drawn as it always was. Else the connector
//! takes the lane a layout kept for it (`lane.rs`), or the way the router finds round the obstacles of the page's scene (`diacraft_route`). A curve has its corners held off the shapes
//! (`curve.rs`), and a label moves along the path to a place that is clear (`spot.rs`).
//!
//! A straight connector goes round nothing. It takes a lane all the same where a layout asks for it.

mod curve;
mod lane;
mod obstacle_routing;
mod spot;

use diacraft_doc::ShapeRef;
use diacraft_route::{Dir, DirSet, End, Outcome, Point, Rect, Request, Wires, Work, enters_any, route};

use crate::draw::connectors::EndFacts;
use crate::draw::label;
use crate::draw::read::Reader;
use crate::draw::route::{self as first_try, P};
use crate::draw::route_clear;
use crate::draw::route_scene::Scene;
use crate::draw::style::PathStyle;

pub(in crate::draw) use lane::Lanes;
pub(in crate::draw) use obstacle_routing::ObstacleRouting;

/// Membership checks in the router are linear in the exemptions. A stack of many boxes covering the ends keeps the old route.
const MAX_EXEMPT: usize = 16;

/// What the measure of a label is charged, in steps of the work: about what a search of a small area costs.
const LABEL_STEPS: u64 = 2_000;

/// Two routes whose costs are nearer than this, in drawing units, cost the same: what the rounding of the router's places leaves (the middle of a room is worked out, not given).
const SAME_COST: f64 = 1.0e-6;

/// The connector a second try is asked for.
pub(in crate::draw) struct Asked<'a> {
    pub id: u32,
    pub style: PathStyle,
    /// The path the two ends give, in page coordinates, after resolving glue and routing round the glued shapes.
    pub path: &'a [P],
    pub ends: [&'a EndFacts; 2],
    /// The shapes the ends are glued to.
    pub glued: [Option<u32>; 2],
    /// Where the connector is, for its label.
    pub at: &'a ShapeRef,
}

/// A way past the shapes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::draw) struct Way {
    /// Its corners, the two ends among them.
    pub corners: Vec<P>,
    /// The control points of the curve a curved connector draws along it, when they are more than its corners.
    pub control: Option<Vec<P>>,
    /// Where the label stands, when it is not where the route alone puts it.
    pub label_at: Option<P>,
}

/// What the second try came to.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::draw) enum Second {
    /// The first path meets no shape.
    Clear,
    Past(Way),
    /// There is no way past the shapes.
    NoWay,
    /// The search was given up before it was done.
    GivenUp(GivenUp),
}

/// Why a search for a way was given up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw) enum GivenUp {
    /// The work of the edit, or of one route, ran out.
    Work,
    /// The way has more corners than a route may have.
    Corners,
}

/// The obstacles one connector has to pass.
struct Field<'a, 'r> {
    scene: &'a Scene,
    work: &'a mut Work,
    ends: [Point; 2],
    /// The obstacles that are none for this connector, since they hold an end of it.
    exempt: Vec<u32>,
    /// Those and the shapes the ends are glued to, whose real outlines the first path and [`route_clear::crosses`] keep to.
    passed: Vec<u32>,
    /// The connector, and its label once it is asked for.
    connector: (&'a Reader<'r>, &'a ShapeRef),
    label: Option<Option<label::Own>>,
}

/// A place an end of a search may be at, and the way it leaves by, if it has one.
type Start = (Point, Option<Dir>);

impl<'a, 'r> Field<'a, 'r> {
    /// `None` for ends that are no places or one place.
    fn new(
        scene: &'a Scene,
        work: &'a mut Work,
        connector: (&'a Reader<'r>, &'a ShapeRef),
        asked: &Asked<'_>,
    ) -> Result<Option<Field<'a, 'r>>, GivenUp> {
        let (Some(&begin), Some(&end)) = (asked.path.first(), asked.path.last()) else { return Ok(None) };
        let ends = [begin, end].map(|(x, y)| Point::new(x, y));
        if !ends.iter().all(Point::is_ok) || ends[0] == ends[1] {
            return Ok(None);
        }
        let mut exempt = Vec::new();
        // Only a shape whose box holds an end is none. One that holds just the place a stub reaches is gone round: the router shortens that stub (item 4, item 5).
        for at in ends {
            exempt.extend(holders(scene, work, at).ok_or(GivenUp::Work)?);
        }
        exempt.sort_unstable();
        exempt.dedup();
        if exempt.len() > MAX_EXEMPT {
            return Ok(None);
        }
        let passed = exempt.iter().copied().chain(asked.glued.into_iter().flatten()).collect();
        Ok(Some(Field { scene, work, ends, exempt, passed, connector, label: None }))
    }

    /// The connector's own label, as a route places it: measured the first time it is asked for, at a charge of [`LABEL_STEPS`].
    fn label(&mut self) -> Option<label::Own> {
        if let Some(known) = self.label {
            return known;
        }
        let own = self.work.charge(LABEL_STEPS).then(|| label::own(self.connector.0, self.connector.1)).flatten();
        self.label = Some(own);
        own
    }

    /// Whether a leg of `path` goes into an obstacle.
    fn meets(&mut self, path: &[P]) -> bool {
        let points: Vec<Point> = path.iter().map(|&(x, y)| Point::new(x, y)).collect();
        enters_any(self.scene.obstacles(), &points, &self.passed, self.work)
    }

    /// Whether what a connector of `style` draws along `corners` goes into an obstacle.
    fn meets_drawn(&mut self, corners: &[P], style: PathStyle) -> bool {
        self.meets(corners) || (style == PathStyle::Curved && corners.len() > 2 && self.meets(&curve::drawn_along(corners)))
    }

    /// The gap a path aims to keep from a shape, the smaller of the two axes.
    fn clearance(&self) -> f64 {
        let (x, y) = self.scene.settings().clearance;
        x.min(y)
    }

    fn second(&mut self, asked: &Asked<'_>, lane: Option<&diacraft_layout::Lane>) -> Second {
        let is_clear = !self.meets_drawn(asked.path, asked.style);
        if is_clear && lane.is_none() {
            return Second::Clear;
        }
        if is_clear {
            // A layout places labels too: one that meets a shape moves along the path, or goes to the lane with its connector.
            let Some(label) = self.label() else { return Second::Clear };
            match spot::find(self, asked.path, asked.path, label, None) {
                spot::Spot::AsRouted => return Second::Clear,
                spot::Spot::At(at) => return Second::Past(Way { corners: asked.path.to_vec(), label_at: Some(at), ..Way::default() }),
                spot::Spot::None => {}
            }
        }
        if let Some(lane) = lane
            && let Some(corners) = lane::through(self, asked, lane)
        {
            return Second::Past(self.way(corners, asked, lane.label));
        }
        if is_clear {
            return Second::Clear;
        }
        if asked.style == PathStyle::Curved && !self.meets(asked.path) {
            return Second::Past(self.way(asked.path.to_vec(), asked, None));
        }
        if asked.style == PathStyle::Straight {
            return Second::NoWay;
        }
        match self.round(asked) {
            Ok(Some(corners)) => Second::Past(self.way(corners, asked, None)),
            Ok(None) => Second::NoWay,
            Err(given_up) => Second::GivenUp(given_up),
        }
    }

    /// The way round the obstacles that the router finds (item 5): from each place an end may leave from ([`starts`]), the cheapest, and of two as cheap the one of fewer
    /// bends; the first found of two alike.
    fn round(&mut self, asked: &Asked<'_>) -> Result<Option<Vec<P>>, GivenUp> {
        let [begin, end] = self.ends;
        let [from, to] = asked.ends;
        let bend = self.scene.settings().bend;
        let mut best: Option<(f64, usize, Vec<P>)> = None;
        for first in starts(begin, from) {
            for last in starts(end, to) {
                let Some(corners) = self.search([first, last], asked)? else { continue };
                let (cost, bends) = price(&corners, bend);
                if best.as_ref().is_none_or(|(least, fewest, _)| cost < least - SAME_COST || (cost <= least + SAME_COST && bends < *fewest)) {
                    best = Some((cost, bends, corners));
                }
            }
        }
        Ok(best.map(|(_, _, corners)| corners))
    }

    /// One search of the router between the ends `starts`, each a place and the way it leaves, if any: the shapes that hold either of them are none for it.
    fn search(&mut self, starts: [Start; 2], asked: &Asked<'_>) -> Result<Option<Vec<P>>, GivenUp> {
        let mut exempt = self.exempt.clone();
        for (at, _) in starts {
            exempt.extend(holders(self.scene, self.work, at).ok_or(GivenUp::Work)?);
        }
        exempt.sort_unstable();
        exempt.dedup();
        let [(begin, begin_way), (end, end_way)] = starts;
        let end_of = |at: Point, way: Option<Dir>, stands_on: Option<u32>| End { at, ways: way.map_or(DirSet::ANY, DirSet::only), stands_on };
        let request =
            Request { begin: end_of(begin, begin_way, asked.glued[0]), end: end_of(end, end_way, asked.glued[1]), exempt, glued: asked.glued };
        // The search avoids shapes only. The existing wires include this connector's previous path.
        let wires = Wires::new(Vec::new());
        match route(self.scene.obstacles(), &wires, &request, &self.scene.settings(), self.work) {
            Outcome::Routed { points, .. } => {
                let corners: Vec<P> = points.into_iter().map(|point| (point.x, point.y)).collect();
                let ways = [begin_way.map(first_way), end_way.map(first_way)];
                Ok(Some(corners).filter(|corners| !crosses_glued_leaving(corners, ways, asked)))
            }
            Outcome::NoWay => Ok(None),
            Outcome::OutOfWork => Err(GivenUp::Work),
            Outcome::Refused(_) => Err(GivenUp::Corners),
        }
    }

    /// The way along `corners`, with the curve and the label it carries. `kept` is the place a layout kept for the label.
    fn way(&mut self, corners: Vec<P>, asked: &Asked<'_>, kept: Option<P>) -> Way {
        let control = (asked.style == PathStyle::Curved).then(|| curve::control(self, &corners)).flatten();
        let drawn = match asked.style {
            PathStyle::Curved => control.as_ref().map_or_else(|| curve::drawn_along(&corners), |control| curve::drawn(control)),
            _ => corners.clone(),
        };
        let label_at = self.label().and_then(|label| match spot::find(self, &corners, &drawn, label, kept) {
            spot::Spot::At(at) => Some(at),
            spot::Spot::AsRouted | spot::Spot::None => None,
        });
        Way { corners, control, label_at }
    }
}

/// An exempt axis-aligned box may still hold a glued shape the route must not cross.
fn crosses_glued(corners: &[P], asked: &Asked<'_>) -> bool {
    let [from, to] = asked.ends;
    crosses_glued_leaving(corners, [from.dir, to.dir], asked)
}

/// [`crosses_glued`] for a route whose ends are its first and last corner and leave by `ways`.
fn crosses_glued_leaving(corners: &[P], ways: [Option<first_try::Dir>; 2], asked: &Asked<'_>) -> bool {
    let (Some(&begin), Some(&end)) = (corners.first(), corners.last()) else { return true };
    let [from, to] = asked.ends;
    route_clear::crosses(corners, begin, ways[0], end, ways[1], from.quad.as_ref(), to.quad.as_ref())
}

/// Where an end at `at` may leave from (item 5): an end glued to the whole of a shape whose box is level and upright from where it is and from the middle of each other side of
/// the box, outward; any other end from where it is, the way its point faces.
fn starts(at: Point, facts: &EndFacts) -> Vec<Start> {
    let here = (at, facts.dir.map(router_way));
    let Some(sides) = facts.quad.as_ref().filter(|_| facts.whole).and_then(sides) else { return vec![here] };
    std::iter::once(here).chain(sides.into_iter().filter(|&(_, way)| Some(way) != here.1).map(|(at, way)| (at, Some(way)))).collect()
}

/// The middle of each side of the box `quad`, and the way out of it, right, up, left and down: `None` for a box that is not level and upright, or has no area.
fn sides(quad: &route_clear::Quad) -> Option<[(Point, Dir); 4]> {
    let (x0, x1) = quad.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.0), hi.max(p.0)));
    let (y0, y1) = quad.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.1), hi.max(p.1)));
    let on_box = |v: f64, lo: f64, hi: f64| (v - lo).abs() <= SAME_COST || (v - hi).abs() <= SAME_COST;
    let is_box = quad.iter().all(|p| on_box(p.0, x0, x1) && on_box(p.1, y0, y1)) && x1 - x0 > SAME_COST && y1 - y0 > SAME_COST;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    is_box
        .then(|| [(Point::new(x1, cy), Dir::Right), (Point::new(cx, y1), Dir::Up), (Point::new(x0, cy), Dir::Left), (Point::new(cx, y0), Dir::Down)])
}

/// What a route along `corners` costs, its length and `bend` for each corner between its ends, and how many corners those are.
#[expect(clippy::cast_precision_loss, reason = "the router's route holds at most MAX_ROUTE_POINTS (48) corners, exact in f64")]
fn price(corners: &[P], bend: f64) -> (f64, usize) {
    let length: f64 = corners.windows(2).filter_map(|leg| Some((leg.get(1)?.0 - leg.first()?.0).hypot(leg.get(1)?.1 - leg.first()?.1))).sum();
    let bends = corners.len().saturating_sub(2);
    (length + bend * bends as f64, bends)
}

/// A way of the router as the first try has it.
fn first_way(dir: Dir) -> first_try::Dir {
    match dir {
        Dir::Right => first_try::Dir::Right,
        Dir::Up => first_try::Dir::Up,
        Dir::Left => first_try::Dir::Left,
        Dir::Down => first_try::Dir::Down,
    }
}

/// The obstacles whose box holds `at`, its sides left out. `None` when the work ran out, or a query was cut.
fn holders(scene: &Scene, work: &mut Work, at: Point) -> Option<Vec<u32>> {
    let query = scene.obstacles().query(&Rect::of(at, at), work);
    if query.cut || work.is_spent() {
        return None;
    }
    let holds = |rect: &Rect| rect.x0 < at.x && at.x < rect.x1 && rect.y0 < at.y && at.y < rect.y1;
    Some(query.hits.into_iter().filter(|obstacle| holds(&obstacle.rect)).map(|obstacle| obstacle.id).collect())
}

/// A way of the first try as the router has it.
fn router_way(dir: first_try::Dir) -> Dir {
    match dir {
        first_try::Dir::Right => Dir::Right,
        first_try::Dir::Up => Dir::Up,
        first_try::Dir::Left => Dir::Left,
        first_try::Dir::Down => Dir::Down,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/obstacle_detour/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/obstacle_detour/kani_proofs.rs"]
mod kani_proofs;
