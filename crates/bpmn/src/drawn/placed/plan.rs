//! What one diagram shows, sorted into pools, shapes and connectors before anything is placed.

use std::collections::{HashMap, HashSet};

use super::{Enclosure, Shown, place, thing};
use crate::error::Error;
use crate::geometry::{Extent, Scale, units_per_inch};
use crate::model::{End, Link, Page};
use crate::notes::class;
use crate::raw::{Drawn, Owner, RawDiagram, RawEdge, RawShape, Ref};
use crate::resolve::{Model, Thing};

/// A connector of the page: the flow, its edge and its two ends.
struct Drawable<'d, 'a> {
    flow: usize,
    edge: &'d RawEdge<'a>,
    from: End,
    to: End,
}

/// What one diagram shows, sorted into pools, shapes and connectors before anything is placed.
pub(super) struct Plan<'d, 'a, 'm> {
    diagram: &'d RawDiagram<'a>,
    pub(super) diagrams: &'d [RawDiagram<'a>],
    pub(super) model: &'m mut Model<'a>,
    participants: Vec<(usize, &'d RawShape<'a>)>,
    /// The lanes of each process, in the order the processes are met.
    lanes: Vec<(usize, Vec<(usize, &'d RawShape<'a>)>)>,
    nodes: Vec<(usize, &'d RawShape<'a>)>,
    ends: HashMap<Thing, End>,
}

impl<'d, 'a, 'm> Plan<'d, 'a, 'm> {
    pub(super) fn new(diagram: &'d RawDiagram<'a>, diagrams: &'d [RawDiagram<'a>], model: &'m mut Model<'a>) -> Plan<'d, 'a, 'm> {
        Plan { diagram, diagrams, model, participants: Vec::new(), lanes: Vec::new(), nodes: Vec::new(), ends: HashMap::new() }
    }

    pub(super) fn page(mut self, shown: &mut Shown) -> Result<Page, Error> {
        let units = self.units();
        self.sort_shapes(shown)?;
        let pools = self.sort_pools(shown)?;
        let links = self.sort_edges(shown)?;
        let mut extent = Extent::default();
        for shape in self.participants.iter().chain(self.lanes.iter().flat_map(|(_, lanes)| lanes)).chain(&self.nodes).map(|(_, shape)| *shape) {
            shape.bounds.valid().iter().chain(&shape.label).for_each(|bounds| extent.take_box(bounds));
        }
        for link in &links {
            link.edge.points.iter().for_each(|point| extent.take(*point));
            link.edge.label.iter().for_each(|bounds| extent.take_box(bounds));
        }
        let scale = Scale::new(&extent, units);
        let has_drawing = extent != Extent::default();
        let pools = pools.into_iter().map(|pool| pool.placed(self.model, &scale)).collect();
        let nodes = self.nodes.iter().filter_map(|(at, shape)| {
            let mut node = self.model.shape(*at, place(shape, &scale))?;
            (node.is_expanded, node.has_marker) = (shape.is_expanded, shape.has_marker);
            Some(node)
        });
        let nodes = nodes.collect();
        let links = links.iter().filter_map(|link| self.link(link, &scale)).collect();
        let size = has_drawing.then(|| scale.page());
        Ok(Page { name: self.diagram.name.to_string(), size, pools, nodes, links, areas: Vec::new() })
    }

    /// The units in an inch, and the note that says which.
    fn units(&mut self) -> f64 {
        let notes = &mut self.model.raw.notes;
        let Some(written) = self.diagram.resolution else {
            let units = units_per_inch(None);
            notes.add(class::UNITS_USED, &format!("{units}: no resolution"));
            return units;
        };
        let said: Option<f64> = written.trim().parse().ok();
        let units = units_per_inch(said);
        if said == Some(units) {
            notes.add(class::UNITS_USED, &format!("{units}: resolution"));
        } else {
            notes.add(class::UNITS_USED, &format!("{units}: resolution not usable"));
            notes.add(class::RESOLUTION_IGNORED, &written.chars().take(30).collect::<String>());
        }
        units
    }

    /// Sorts the shapes by what they show, in the order of the plane, and counts those that show nothing or a thing twice.
    fn sort_shapes(&mut self, shown: &mut Shown) -> Result<(), Error> {
        let mut seen = HashSet::new();
        let diagram = self.diagram;
        for shape in &diagram.shapes {
            let owner = shape.of.as_ref().and_then(|of| self.model.raw.owner(of));
            if owner == Some(Owner::Dropped) {
                continue;
            }
            let Some(thing) = thing(owner).filter(|thing| !matches!(thing, Thing::Flow(_))) else {
                self.unresolved(shape.id, shape.of.as_ref());
                continue;
            };
            let id = shape.of.and_then(|of| of.id).unwrap_or_default();
            if !seen.insert(thing) {
                self.model.raw.notes.add(class::DEPICTED_TWICE, id);
                continue;
            }
            if shape.bounds.valid().is_none() {
                self.model.raw.notes.add(class::BOUNDS_INVALID, id);
            }
            match thing {
                Thing::Participant(at) => self.participants.push((at, shape)),
                Thing::Lane(at) => self.add_lane(at, shape),
                Thing::Node(at) => {
                    shown.add_node()?;
                    self.model.tell_boundary(at, shown);
                    self.nodes.push((at, shape));
                }
                Thing::Flow(_) => {}
            }
            // Each participant is a pool, and so is each process whose lanes are shown. What is in one is looked for among all of them, so too many are refused at the first that is.
            shown.check_pools(self.participants.len().max(self.lanes.len()))?;
            shown.things.insert(thing);
        }
        self.bring_forward();
        for (place, (at, _)) in self.nodes.iter().enumerate() {
            self.ends.insert(Thing::Node(*at), End::Node(place));
        }
        Ok(())
    }

    fn unresolved(&mut self, id: &str, of: Option<&Ref<'_>>) {
        let case = if id.is_empty() { of.and_then(|of| of.id).unwrap_or_default() } else { id };
        self.model.raw.notes.add(class::DI_UNRESOLVED, case);
    }

    fn add_lane(&mut self, at: usize, shape: &'d RawShape<'a>) {
        let Some(process) = self.model.raw.lanes.get(at).map(|lane| lane.process) else { return };
        match self.lanes.iter_mut().find(|(of, _)| *of == process) {
            Some((_, lanes)) => lanes.push((at, shape)),
            None => self.lanes.push((process, vec![(at, shape)])),
        }
    }

    /// Puts a boundary event that the plane lists before its activity right after it, so that it is in front.
    fn bring_forward(&mut self) {
        let places: HashMap<usize, usize> = self.nodes.iter().enumerate().map(|(place, (at, _))| (*at, place)).collect();
        let mut order: Vec<(usize, bool, usize)> = Vec::with_capacity(self.nodes.len());
        for (place, (at, _)) in self.nodes.iter().enumerate() {
            let activity = self.model.attached.get(*at).copied().flatten().and_then(|activity| places.get(&activity)).copied();
            order.push(activity.filter(|activity| *activity > place).map_or((place, false, place), |activity| (activity, true, place)));
        }
        order.sort_unstable();
        self.nodes = order.iter().filter_map(|(_, _, place)| self.nodes.get(*place).copied()).collect();
    }

    /// The pools: those of the participants shown, then one for each process whose lanes are shown without one.
    fn sort_pools(&mut self, shown: &mut Shown) -> Result<Vec<Enclosure<'d, 'a>>, Error> {
        let mut lanes = std::mem::take(&mut self.lanes);
        let mut pools: Vec<Enclosure<'d, 'a>> = Vec::new();
        for (at, shape) in &self.participants {
            let process = self.model.shows.get(*at).copied().flatten();
            let own = lanes.iter().position(|(of, _)| Some(*of) == process).map(|place| lanes.remove(place).1).unwrap_or_default();
            let Some((label, many)) = self.model.participant(*at) else { continue };
            self.ends.insert(Thing::Participant(*at), End::Pool(pools.len()));
            pools.push(Enclosure { label, many, is_vertical: shape.is_vertical, shape: Some(*shape), lanes: own });
        }
        for (process, own) in lanes {
            let Some(label) = self.model.pool_of_process(process, shown) else { continue };
            // No pool says which way the lanes lie, so the first of them does.
            let is_vertical = own.first().is_some_and(|(_, shape)| shape.is_vertical);
            pools.push(Enclosure { label, many: false, is_vertical, shape: None, lanes: own });
        }
        for (place, pool) in pools.iter_mut().enumerate() {
            let is_vertical = pool.is_vertical;
            pool.lanes.sort_by(|(_, one), (_, other)| along(one, is_vertical).total_cmp(&along(other, is_vertical)));
            shown.add_pool(pool.lanes.len())?;
            for (lane, (at, _)) in pool.lanes.iter().enumerate() {
                self.ends.insert(Thing::Lane(*at), End::Lane { pool: place, lane });
            }
        }
        // The pools are put back for the extent, which their shapes are in.
        self.lanes = pools.iter().map(|pool| (0, pool.lanes.clone())).collect();
        Ok(pools)
    }

    /// Sorts the edges whose flow and whose two ends are on the page, and counts those that show nothing or a flow twice.
    fn sort_edges(&mut self, shown: &mut Shown) -> Result<Vec<Drawable<'d, 'a>>, Error> {
        let mut seen = HashSet::new();
        let mut links = Vec::new();
        let diagram = self.diagram;
        for edge in &diagram.edges {
            let owner = edge.of.as_ref().and_then(|of| self.model.raw.owner(of));
            let flow = match owner {
                Some(Owner::Flow(flow)) => flow,
                Some(Owner::Dropped) => continue,
                _ if edge.of.is_none() && self.joins_an_edge(edge) => {
                    self.model.raw.notes.add(class::NOT_CARRIED, "data association to a sequence flow");
                    continue;
                }
                _ => {
                    self.unresolved(edge.id, edge.of.as_ref());
                    continue;
                }
            };
            let id = edge.of.and_then(|of| of.id).unwrap_or_default();
            if !seen.insert(flow) {
                self.model.raw.notes.add(class::DEPICTED_TWICE, id);
                continue;
            }
            let Some((from, to)) = self.ends_of(flow, edge) else { continue };
            let is_free = from == End::Free || to == End::Free;
            if edge.points.len() < 2 || !edge.is_whole {
                self.model.raw.notes.add(class::EDGE_PATH_INVALID, id);
            }
            // An end at nothing that holds glue is where the path ends, so a flow with neither has no place.
            if is_free && edge.points.len() < 2 {
                continue;
            }
            for _ in [from, to].iter().filter(|end| **end == End::Free) {
                self.model.raw.notes.add(class::END_UNGLUED, id);
            }
            if edge.has_envelope {
                self.model.raw.notes.add(class::MESSAGE_DECORATOR_DROPPED, id);
            }
            shown.add_link()?;
            shown.things.insert(Thing::Flow(flow));
            links.push(Drawable { flow, edge, from, to });
        }
        Ok(links)
    }

    /// Whether `edge`, which shows no element, is drawn from or to another edge: data that goes along a sequence flow.
    fn joins_an_edge(&self, edge: &RawEdge<'_>) -> bool {
        [edge.from, edge.to].iter().flatten().any(|end| matches!(end.id.and_then(|id| self.model.raw.drawn.get(id)), Some(Drawn::Edge(..))))
    }

    /// The two ends of the flow at `flow`, `None` when one is not on the page or the flow was not made.
    fn ends_of(&mut self, flow: usize, edge: &RawEdge<'a>) -> Option<(End, End)> {
        let sides = self.model.sides.get(flow)?.as_ref()?;
        let end = |thing: &Thing| if matches!(thing, Thing::Flow(_)) { Some(End::Free) } else { self.ends.get(thing).copied() };
        let mut sources = sides.from.iter().filter_map(end);
        let (first, more) = (sources.next(), sources.count());
        let to = sides.to.first().and_then(end);
        let from = self.drawn_end(edge.from, edge).or(first);
        let to = self.drawn_end(edge.to, edge).or(to);
        let ends = from.zip(to)?;
        self.model.tell_sources(flow, more.saturating_add(1));
        Some(ends)
    }

    /// The end the edge itself names, which wins over the model's. One that names nothing of the page is counted.
    fn drawn_end(&mut self, end: Option<Ref<'a>>, edge: &RawEdge<'a>) -> Option<End> {
        let end = end?;
        let of = match end.id.and_then(|id| self.model.raw.drawn.get(id)).copied() {
            Some(Drawn::Shape(at, place)) => self.diagrams.get(at).and_then(|diagram| diagram.shapes.get(place)).and_then(|shape| shape.of),
            Some(Drawn::Edge(..)) => return Some(End::Free),
            None => None,
        };
        let found = of.and_then(|of| thing(self.model.raw.owner(&of))).and_then(|thing| self.ends.get(&thing)).copied();
        if found.is_none() {
            self.unresolved(edge.id, Some(&end));
        }
        found
    }

    fn link(&self, link: &Drawable<'_, '_>, scale: &Scale) -> Option<Link> {
        let (label, kind) = self.model.link(link.flow)?;
        let points = &link.edge.points;
        let path = if points.len() < 2 { Vec::new() } else { points.iter().map(|point| scale.point(*point)).collect() };
        Some(Link { label, kind, from: link.from, to: link.to, path })
    }
}

/// The place of a lane along its pool's thickness.
fn along(shape: &RawShape<'_>, is_vertical: bool) -> f64 {
    shape.bounds.valid().map_or(f64::INFINITY, |bounds| if is_vertical { bounds.x } else { bounds.y })
}
