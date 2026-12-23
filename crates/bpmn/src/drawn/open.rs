//! The page of a file that has no diagram: every process of it, each an area of its own, for DiaCraft to lay out.

use std::collections::{HashMap, HashSet};

use super::{Shown, is_step};
use crate::error::Error;
use crate::model::{Area, End, Label, Lane, Link, Page, Place, Pool, Step};
use crate::notes::class;
use crate::rank::ranks;
use crate::raw::{Inside, Origin, Owner, Sort};
use crate::resolve::{Model, Thing};

/// The page being made, and where on it each element is.
struct Build<'m, 'a> {
    model: &'m mut Model<'a>,
    page: Page,
    ends: HashMap<Thing, End>,
    /// The sequence flows inside each process ([`flows_by_process`]).
    flows: HashMap<Option<usize>, Vec<(usize, usize)>>,
}

impl Build<'_, '_> {
    /// Adds a pool with the lanes of `process`, or with one that has no name. → its place in the page's list.
    fn pool(&mut self, label: Label, many: bool, process: Option<usize>, shown: &mut Shown) -> Result<usize, Error> {
        let at = self.page.pools.len();
        let held = process.and_then(|process| self.model.raw.processes.get(process)).map(|process| process.lanes.clone()).unwrap_or_default();
        shown.add_pool(held.len())?;
        let mut lanes = Vec::with_capacity(held.len().max(1));
        for (place, lane) in held.iter().enumerate() {
            lanes.extend(self.model.lane(*lane, 0.0));
            self.ends.insert(Thing::Lane(*lane), End::Lane { pool: at, lane: place });
            shown.things.insert(Thing::Lane(*lane));
        }
        if lanes.is_empty() {
            lanes.push(Lane::default());
        }
        self.page.pools.push(Pool { label, many, is_vertical: false, place: Place::Open, strip: None, lanes });
        Ok(at)
    }

    /// Adds the shapes `nodes` of `process`, in `pool` when it has one.
    fn area(&mut self, pool: Option<usize>, process: Option<usize>, nodes: &[usize], shown: &mut Shown) -> Result<(), Error> {
        if pool.is_none() && nodes.is_empty() {
            return Ok(());
        }
        let mut area = Area { pool, ..Area::default() };
        let here: HashSet<usize> = nodes.iter().copied().collect();
        let activity = |model: &Model<'_>, at: usize| model.attached.get(at).copied().flatten().filter(|activity| here.contains(activity));
        // The events on an activity are in front of it, so they come last.
        let (mut first, mut last) = (Vec::new(), Vec::new());
        for at in nodes {
            if activity(self.model, *at).is_some() { last.push(*at) } else { first.push(*at) }
        }
        let lanes = self.lanes_of(process);
        let ranks = self.ranks(process, nodes);
        for at in first.iter().chain(&last) {
            let place = self.page.nodes.len();
            let Some(mut node) = self.model.shape(*at, Place::Open) else { continue };
            shown.add_node()?;
            self.model.tell_boundary(*at, shown);
            shown.things.insert(Thing::Node(*at));
            self.ends.insert(Thing::Node(*at), End::Node(place));
            match activity(self.model, *at).and_then(|activity| self.ends.get(&Thing::Node(activity))) {
                Some(End::Node(activity)) => node.attached = Some(*activity),
                _ if is_step(&node.kind) => {
                    let (lane, rank) = (lanes.get(at).copied().unwrap_or_default(), ranks.get(at).copied().unwrap_or_default());
                    area.steps.push(Step { node: place, lane, rank });
                }
                _ => area.loose.push(place),
            }
            self.page.nodes.push(node);
        }
        self.page.areas.push(area);
        Ok(())
    }

    /// The lane each node of `process` is in, by the nodes its lanes name. The first that names one has it.
    fn lanes_of(&mut self, process: Option<usize>) -> HashMap<usize, usize> {
        let mut found = HashMap::new();
        let lanes = process.and_then(|process| self.model.raw.processes.get(process)).map(|process| process.lanes.clone()).unwrap_or_default();
        for (place, lane) in lanes.iter().enumerate() {
            let Some((id, members)) = self.model.raw.lanes.get(*lane).map(|lane| (lane.id, lane.members.clone())) else { continue };
            for member in &members {
                match self.model.raw.owner(member) {
                    Some(Owner::Node(at)) => {
                        found.entry(at).or_insert(place);
                    }
                    _ => self.model.raw.notes.add(class::REFERENCE_UNRESOLVED, &crate::notes::case(id, member.attribute)),
                }
            }
        }
        found
    }

    /// How far each of `nodes`, those of `process`, is along the sequence flows between them.
    fn ranks(&self, process: Option<usize>, nodes: &[usize]) -> HashMap<usize, usize> {
        let places: HashMap<usize, usize> = nodes.iter().enumerate().map(|(place, at)| (*at, place)).collect();
        let flows = self.flows.get(&process).into_iter().flatten();
        let flows: Vec<(usize, usize)> = flows.filter_map(|(from, to)| places.get(from).copied().zip(places.get(to).copied())).collect();
        nodes.iter().copied().zip(ranks(nodes.len(), &flows)).collect()
    }

    /// Adds the connectors whose two ends are on the page: first those between shapes, then those with an end on another connector.
    fn links(&mut self, shown: &mut Shown) -> Result<(), Error> {
        for on_flows in [false, true] {
            for at in 0..self.model.raw.flows.len() {
                let Some(Some(sides)) = self.model.sides.get(at) else { continue };
                if shown.things.contains(&Thing::Flow(at)) || on_flows != is_on_flow(sides) {
                    continue;
                }
                let end = |thing: &Thing| self.ends.get(thing).copied();
                let mut sources = sides.from.iter().filter_map(end);
                let (from, more) = (sources.next(), sources.count());
                let Some((from, to)) = from.zip(sides.to.first().and_then(end)) else { continue };
                let Some((label, kind)) = self.model.link(at) else { continue };
                shown.add_link()?;
                shown.things.insert(Thing::Flow(at));
                self.model.tell_sources(at, more.saturating_add(1));
                if on_flows {
                    self.model.raw.notes.add(class::END_UNGLUED, &label.id);
                } else {
                    // Only a connector between shapes has a middle that another can be drawn to.
                    self.ends.insert(Thing::Flow(at), End::Link(self.page.links.len()));
                }
                self.page.links.push(Link { label, kind, from, to, path: Vec::new() });
            }
        }
        Ok(())
    }
}

pub(super) fn page(model: &mut Model<'_>, shown: &mut Shown) -> Result<Page, Error> {
    hide_contents(model, shown);
    let mut by_process: HashMap<Option<usize>, Vec<usize>> = HashMap::new();
    for (at, node) in model.raw.nodes.iter().enumerate() {
        let is_drawn =
            matches!(node.origin, Origin::Step | Origin::Boundary | Origin::DataObjectReference | Origin::DataStoreReference | Origin::Annotation);
        if is_drawn && node.inside.parent.is_none() {
            by_process.entry(node.inside.process).or_default().push(at);
        }
    }
    let flows = flows_by_process(model, &by_process);
    let mut build = Build { model, page: Page::default(), ends: HashMap::new(), flows };
    for at in 0..build.model.raw.participants.len() {
        let process = build.model.shows.get(at).copied().flatten();
        let Some((label, many)) = build.model.participant(at) else { continue };
        let pool = build.pool(label, many, process, shown)?;
        build.ends.insert(Thing::Participant(at), End::Pool(pool));
        shown.things.insert(Thing::Participant(at));
        let nodes = process.and_then(|process| by_process.remove(&Some(process))).unwrap_or_default();
        build.area(Some(pool), process, &nodes, shown)?;
    }
    for process in 0..build.model.raw.processes.len() {
        if build.model.shows.contains(&Some(process)) {
            continue;
        }
        let nodes = by_process.remove(&Some(process)).unwrap_or_default();
        let has_lanes = build.model.raw.processes.get(process).is_some_and(|process| !process.lanes.is_empty());
        let pool = if has_lanes {
            let Some(label) = build.model.pool_of_process(process, shown) else { continue };
            Some(build.pool(label, false, Some(process), shown)?)
        } else {
            None
        };
        build.area(pool, Some(process), &nodes, shown)?;
    }
    // The annotations of a collaboration, which are in no process.
    build.area(None, None, &by_process.remove(&None).unwrap_or_default(), shown)?;
    build.links(shown)?;
    if !build.page.areas.is_empty() {
        build.model.raw.notes.add(class::LAYOUT_MADE, "no diagram");
    }
    Ok(build.page)
}

/// Counts each sub-process that holds something, drawn closed, and takes what it holds out of what is told to be missing.
fn hide_contents(model: &mut Model<'_>, shown: &mut Shown) {
    let mut holders = HashSet::new();
    let mut hide = |thing: Thing, inside: Inside| {
        if let Some(parent) = inside.parent {
            holders.insert(parent);
            shown.things.insert(thing);
        }
    };
    model.raw.nodes.iter().enumerate().for_each(|(at, node)| hide(Thing::Node(at), node.inside));
    model.raw.flows.iter().enumerate().for_each(|(at, flow)| hide(Thing::Flow(at), flow.inside));
    let mut holders: Vec<usize> = holders.into_iter().collect();
    holders.sort_unstable();
    for holder in holders {
        if let Some(node) = model.raw.nodes.get(holder).filter(|node| node.inside.parent.is_none()) {
            model.raw.notes.add(class::SUBPROCESS_CONTENT_HIDDEN, node.id);
        }
    }
}

/// The sequence flows between two of the nodes that one process draws, each as the nodes it joins, by the process. They are sorted in one look at the file, however many processes it has.
///
/// A flow from an event on an activity counts as one from the activity, at its place in the file, so that what it leads to comes after the activity.
fn flows_by_process(model: &Model<'_>, drawn: &HashMap<Option<usize>, Vec<usize>>) -> HashMap<Option<usize>, Vec<(usize, usize)>> {
    let homes: HashMap<usize, Option<usize>> = drawn.iter().flat_map(|(process, nodes)| nodes.iter().map(|at| (*at, *process))).collect();
    let mut found: HashMap<Option<usize>, Vec<(usize, usize)>> = HashMap::new();
    for (flow, sides) in model.raw.flows.iter().zip(&model.sides) {
        let Some(sides) = sides.as_ref().filter(|_| matches!(flow.sort, Sort::Sequence { .. })) else { continue };
        let (Some(Thing::Node(from)), Some(Thing::Node(to))) = (sides.from.first(), sides.to.first()) else { continue };
        let Some(home) = homes.get(to) else { continue };
        let activity = model.attached.get(*from).copied().flatten().filter(|activity| homes.get(activity) == Some(home));
        let from = activity.unwrap_or(*from);
        if homes.get(&from) == Some(home) {
            found.entry(*home).or_default().push((from, *to));
        }
    }
    found
}

/// Whether a side of a flow is another flow.
fn is_on_flow(sides: &crate::resolve::Sides) -> bool {
    sides.from.iter().chain(&sides.to).any(|thing| matches!(thing, Thing::Flow(_)))
}
