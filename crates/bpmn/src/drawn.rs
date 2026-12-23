//! What each page of the drawing holds: what its diagram shows, or, for a file with no diagram, every process the file has.

mod open;
mod placed;

use std::collections::HashSet;
use std::sync::Arc;

use crate::error::Error;
use crate::limits::{MAX_LANES, MAX_LINKS, MAX_NODES, MAX_POOLS};
use crate::model::{Drawing, Kind, Label, Lane, LinkKind, Node, Place};
use crate::notes::{case, class};
use crate::raw::{Origin, Sort};
use crate::resolve::{Model, Thing};

/// What the pages made so far draw, and how much of it.
#[derive(Default)]
struct Shown {
    /// Everything some page draws, and everything that is not to be told of as missing.
    things: HashSet<Thing>,
    /// The processes whose notes a pool holds.
    described: HashSet<usize>,
    nodes: usize,
    links: usize,
    pools: usize,
}

impl Shown {
    fn add_node(&mut self) -> Result<(), Error> {
        count(&mut self.nodes, 1, MAX_NODES, "shapes")
    }

    fn add_link(&mut self) -> Result<(), Error> {
        count(&mut self.links, 1, MAX_LINKS, "connectors")
    }

    fn add_pool(&mut self, lanes: usize) -> Result<(), Error> {
        if lanes > MAX_LANES {
            return Err(Error::too_large(format!("a pool has more than {MAX_LANES} lanes")));
        }
        count(&mut self.pools, 1, MAX_POOLS, "pools")
    }

    /// Refuses `more` pools than there is room for, before any of them is made.
    fn check_pools(&self, more: usize) -> Result<(), Error> {
        let mut pools = self.pools;
        count(&mut pools, more, MAX_POOLS, "pools")
    }
}

impl Model<'_> {
    /// The shape of the node at `at`, placed at `place`.
    fn shape(&self, at: usize, place: Place) -> Option<Node> {
        let node = self.raw.nodes.get(at)?;
        let (label, kind) = (node.label(), node.kind.clone());
        Some(Node { label, kind, is_expanded: false, has_marker: false, place, attached: None })
    }

    /// The connector of the flow at `at`, with no ends yet.
    fn link(&self, at: usize) -> Option<(Label, LinkKind)> {
        let flow = self.raw.flows.get(at)?;
        let kind = match flow.sort {
            Sort::Sequence { .. } => LinkKind::Sequence(self.conditions.get(at).copied()?),
            Sort::Message => LinkKind::Message,
            Sort::Association(direction) => LinkKind::Association(direction),
            Sort::Input { .. } | Sort::Output { .. } => LinkKind::Data,
        };
        let label =
            Label { id: flow.id.into(), name: Arc::clone(&flow.name), documentation: Arc::clone(&flow.documentation), text: Arc::clone(&flow.name) };
        Some((label, kind))
    }

    fn lane(&self, at: usize, thickness: f64) -> Option<Lane> {
        let lane = self.raw.lanes.get(at)?;
        let label =
            Label { id: lane.id.into(), name: Arc::clone(&lane.name), documentation: Arc::clone(&lane.documentation), text: Arc::clone(&lane.name) };
        Some(Lane { label, thickness })
    }

    fn participant(&self, at: usize) -> Option<(Label, bool)> {
        let one = self.raw.participants.get(at)?;
        let (name, documentation) = (Arc::clone(&one.name), Arc::clone(&one.documentation));
        Some((Label { id: one.id.into(), text: Arc::clone(&name), name, documentation }, one.many))
    }

    /// The label of a pool made for the process at `at`, which no participant shows. It is counted.
    fn pool_of_process(&mut self, at: usize, shown: &mut Shown) -> Option<Label> {
        let process = self.raw.processes.get(at)?;
        let (name, documentation) = (Arc::clone(&process.name), Arc::clone(&process.documentation));
        let label = Label { id: process.id.into(), text: Arc::clone(&name), name, documentation };
        self.raw.notes.add(class::POOL_ADDED, process.id);
        shown.described.insert(at);
        Some(label)
    }

    /// Counts the boundary event at `at`, drawn on its activity: DiaCraft keeps no tie between the two.
    fn tell_boundary(&mut self, at: usize, shown: &Shown) {
        if self.raw.origin(at) == Some(Origin::Boundary) && !shown.things.contains(&Thing::Node(at)) {
            let id = self.raw.nodes.get(at).map_or("", |node| node.id);
            self.raw.notes.add(class::BOUNDARY_UNATTACHED, id);
        }
    }

    /// Counts the sources of the data association at `at` past the one it is drawn from, when `drawn` of them are on the page.
    fn tell_sources(&mut self, at: usize, drawn: usize) {
        let Some(flow) = self.raw.flows.get(at) else { return };
        if drawn > 1 && matches!(flow.sort, Sort::Input { .. }) {
            self.raw.notes.add(class::DATA_ASSOCIATION_EXTRA_SOURCES, flow.id);
        }
    }
}

/// Refuses more than `most` of `what` on all pages together.
fn count(held: &mut usize, more: usize, most: usize, what: &str) -> Result<(), Error> {
    *held = held.saturating_add(more);
    if *held > most { Err(Error::too_large(format!("the drawing would hold more than {most} {what}"))) } else { Ok(()) }
}

/// The pages of `model`.
pub(crate) fn pages(mut model: Model<'_>) -> Result<Drawing, Error> {
    let mut shown = Shown::default();
    let mut pages = placed::pages(&mut model, &mut shown)?;
    // A diagram that makes no page says nothing of where the rest stands.
    let has_diagrams = !pages.is_empty();
    if !has_diagrams {
        pages.push(open::page(&mut model, &mut shown)?);
    }
    tell_missing(&mut model, &shown, has_diagrams);
    Ok(Drawing { pages, notes: model.raw.notes })
}

/// Counts what no page draws, and the notes of processes that no pool holds.
fn tell_missing(model: &mut Model<'_>, shown: &Shown, has_diagrams: bool) {
    let is_missing = |thing: Thing| !shown.things.contains(&thing);
    let mut ids: Vec<&str> = Vec::new();
    for (at, node) in model.raw.nodes.iter().enumerate() {
        let is_shown_by_itself = match node.origin {
            // A data object is shown by the references to it, and a data store of the whole file by those to it.
            Origin::DataObject => !model.referred.contains(&at),
            Origin::DataStore => false,
            // A diagram shows the events that bring a message, seldom the message.
            Origin::Message => !has_diagrams,
            _ => true,
        };
        if is_shown_by_itself && is_missing(Thing::Node(at)) {
            ids.push(node.id);
        }
    }
    ids.extend(model.raw.participants.iter().enumerate().filter(|(at, _)| is_missing(Thing::Participant(*at))).map(|(_, one)| one.id));
    ids.extend(model.raw.lanes.iter().enumerate().filter(|(at, _)| is_missing(Thing::Lane(*at))).map(|(_, lane)| lane.id));
    let flows = model.raw.flows.iter().zip(&model.sides).enumerate();
    ids.extend(flows.filter(|(at, (_, sides))| sides.is_some() && is_missing(Thing::Flow(*at))).map(|(_, (flow, _))| flow.id));
    for id in ids {
        model.raw.notes.add(class::NOT_DEPICTED, id);
    }
    for (at, process) in model.raw.processes.iter().enumerate() {
        if !process.documentation.is_empty() && !shown.described.contains(&at) {
            model.raw.notes.add(class::NOT_CARRIED, &case(process.id, "documentation"));
        }
    }
}

/// Whether a node is a step of a sequence, which a pool's columns hold.
fn is_step(kind: &Kind) -> bool {
    matches!(kind, Kind::Activity { .. } | Kind::Event { .. } | Kind::Gateway(_))
}
