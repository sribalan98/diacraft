//! The walk of a file: its graphs, and in each the nodes and edges of every level.

mod pending;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::data::{Data, plain_label};
use super::{Edge, End, Graph, Node};
use crate::budget::Budget;
use crate::error::Error;
use crate::keys::{Domain, Keys};
use crate::label::{self, Owner};
use crate::limits::{MAX_EDGES, MAX_GRAPHS, MAX_NESTING, MAX_NODES};
use crate::look::{Group, read_edge, read_node};
use crate::notes::{Notes, class};
use crate::ns::{At, Space};
use crate::value::flag;

use pending::Pending;

/// What a node and an edge hold beside their texts, values and points, with their places in the tables of the walk.
const NODE_BYTES: usize = 768;
const EDGE_BYTES: usize = 768;

/// The graph at the top being read.
#[derive(Default)]
struct Building<'a> {
    nodes: Vec<Node>,
    places: HashMap<Arc<str>, usize>,
    edges: Vec<Pending<'a>>,
}

/// What a graph takes from what is round it.
#[derive(Clone, Copy)]
struct Around {
    /// Whether its edges are directed unless they say otherwise.
    directed: bool,
    /// The group its nodes are drawn in.
    group: Option<usize>,
    /// How many graphs it is inside.
    depth: usize,
}

struct Walk<'k, 'n> {
    data: Data<'k>,
    /// The ids of the nodes of the whole file.
    ids: HashSet<Arc<str>>,
    nodes: usize,
    edges: usize,
    budget: &'n mut Budget,
    notes: &'n mut Notes,
}

/// Which way an end of a hyperedge points.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    None,
    In,
    Out,
}

impl Walk<'_, '_> {
    fn top(&mut self, el: &At<'_>) -> Result<Graph, Error> {
        let mut building = Building::default();
        self.graph(el, Around { directed: true, group: None, depth: 0 }, &mut building)?;
        let mut edges = Vec::with_capacity(building.edges.len());
        for pending in building.edges {
            let find = |name: &str| building.places.get(name).copied();
            let (Some(source), Some(target)) = (find(pending.ends[0].0), find(pending.ends[1].0)) else {
                self.notes.add(class::EDGE_INVALID, &pending.name());
                continue;
            };
            let mut edge = pending.edge;
            for (end, node, (name, port)) in [(&mut edge.source, source, pending.ends[0]), (&mut edge.target, target, pending.ends[1])] {
                *end = End { node, names_port: port.is_some() };
                if let Some(port) = port {
                    self.notes.add(class::PORT_UNSUPPORTED, &format!("{name}:{port}"));
                }
            }
            edges.push(edge);
        }
        Ok(Graph { id: el.attr("id").map(str::to_owned), nodes: building.nodes, edges })
    }

    fn graph<'a>(&mut self, el: &At<'a>, around: Around, into: &mut Building<'a>) -> Result<(), Error> {
        if around.depth > MAX_NESTING {
            return Err(Error::too_many(MAX_NESTING, "levels of graphs inside each other"));
        }
        let directed = match el.attr("edgedefault") {
            None => around.directed,
            Some("directed") => true,
            Some("undirected") => false,
            Some(name) => {
                self.notes.invalid("edgedefault", name);
                around.directed
            }
        };
        let around = Around { directed, ..around };
        for child in el.children() {
            let child = child?;
            match child.name() {
                _ if child.space != Space::Graphml => {}
                "node" => self.node(&child, around, into)?,
                "edge" => self.edge(&child, around, into)?,
                "hyperedge" => self.hyperedge(&child, into)?,
                "locator" => self.notes.add(class::EXTERNAL_IGNORED, "locator"),
                "data" | "desc" => {}
                name => self.notes.add(class::ELEMENT_UNKNOWN, name),
            }
        }
        self.data.count_unplaced(el, Domain::Graph, self.notes)
    }

    fn node<'a>(&mut self, el: &At<'a>, around: Around, into: &mut Building<'a>) -> Result<(), Error> {
        self.nodes = self.nodes.saturating_add(1);
        if self.nodes > MAX_NODES {
            return Err(Error::too_many(MAX_NODES, "nodes"));
        }
        let id = el.attr("id").unwrap_or_default();
        if id.is_empty() || self.ids.contains(id) {
            self.notes.add(class::NODE_INVALID, id);
            return Ok(());
        }
        self.budget.charge(NODE_BYTES.saturating_add(id.len().saturating_mul(2)))?;
        let name: Arc<str> = Arc::from(id);
        self.ids.insert(Arc::clone(&name));
        let mut held = self.data.read(el, Domain::Node, self.budget, self.notes)?;
        let as_group = if matches!(el.attr("yfiles.foldertype"), Some("group")) {
            Group::Open
        } else if matches!(el.attr("yfiles.foldertype"), Some("folder")) {
            Group::Closed
        } else {
            Group::No
        };
        let drawn = held.look.take().map(|look| read_node(look, (id, as_group), self.notes)).transpose()?;
        let group = drawn.as_ref().map_or(as_group, |drawn| drawn.group);
        if drawn.is_none() && group == Group::Closed {
            self.notes.add(class::GROUP_OPENED, id);
        }
        let (look, labels) = drawn.map_or((None, None), |drawn| (Some(drawn.look), drawn.labels));
        let label = match labels {
            Some(labels) => {
                let size = look.and_then(|look| look.geometry).map(|geometry| (geometry.width, geometry.height));
                label::read(&labels, Owner { id, is_node: true, size }, self.notes)
            }
            None => plain_label(&held, Some(id), id, self.notes),
        };
        label::hold(label.as_ref(), self.budget)?;
        let place = into.nodes.len();
        into.places.insert(name, place);
        let is_group = group != Group::No;
        into.nodes.push(Node { id: id.to_owned(), parent: around.group, is_group, look, label, values: held.values });
        let inside = Around { group: if is_group { Some(place) } else { around.group }, depth: around.depth.saturating_add(1), ..around };
        self.inside_node(el, (id, is_group), inside, into)
    }

    /// What a node holds beside its values: the graph inside it, and its ports, which give the drawing nothing.
    fn inside_node<'a>(&mut self, el: &At<'a>, (id, is_group): (&str, bool), inside: Around, into: &mut Building<'a>) -> Result<(), Error> {
        for child in el.children() {
            let child = child?;
            match child.name() {
                _ if child.space != Space::Graphml => {}
                "graph" => {
                    if !is_group {
                        self.notes.add(class::NESTING_UNFRAMED, id);
                    }
                    self.graph(&child, inside, into)?;
                }
                "port" => self.port(&child)?,
                "locator" => self.notes.add(class::EXTERNAL_IGNORED, "locator"),
                "data" | "desc" => {}
                name => self.notes.add(class::ELEMENT_UNKNOWN, name),
            }
        }
        Ok(())
    }

    /// A port, with those inside it: what it holds has no shape to go to.
    fn port(&mut self, el: &At<'_>) -> Result<(), Error> {
        self.data.count_unplaced(el, Domain::Port, self.notes)?;
        for child in el.children() {
            let child = child?;
            if child.space == Space::Graphml && child.name() == "port" {
                self.port(&child)?;
            }
        }
        Ok(())
    }

    /// Counts one more edge or hyperedge.
    fn count_edge(&mut self) -> Result<(), Error> {
        self.edges = self.edges.saturating_add(1);
        if self.edges > MAX_EDGES {
            return Err(Error::too_many(MAX_EDGES, "edges"));
        }
        self.budget.charge(EDGE_BYTES)
    }

    fn edge<'a>(&mut self, el: &At<'a>, around: Around, into: &mut Building<'a>) -> Result<(), Error> {
        self.count_edge()?;
        let pending = Pending::new(
            el.attr("id"),
            [(el.attr("source"), el.attr("sourceport")), (el.attr("target"), el.attr("targetport"))],
            el.attr("directed").and_then(|text| {
                let found = flag(text);
                if found.is_none() {
                    self.notes.invalid("directed", text);
                }
                found
            }),
            around.directed,
        );
        for child in el.children() {
            let child = child?;
            match child.name() {
                _ if child.space != Space::Graphml => {}
                "data" | "desc" => {}
                "graph" => self.notes.add(class::ELEMENT_UNKNOWN, "edge/graph"),
                name => self.notes.add(class::ELEMENT_UNKNOWN, name),
            }
        }
        let mut held = self.data.read(el, Domain::Edge, self.budget, self.notes)?;
        let name = pending.name();
        let drawn = held.look.take().map(|look| read_edge(&look, self.budget, self.notes)).transpose()?;
        let (look, labels) = drawn.map_or((None, None), |(look, labels)| (Some(look), labels));
        let label = match labels {
            Some(labels) => label::read(&labels, Owner { id: &name, is_node: false, size: None }, self.notes),
            None => plain_label(&held, None, &name, self.notes),
        };
        label::hold(label.as_ref(), self.budget)?;
        let edge = Edge { look, label, values: held.values, ..pending.edge };
        into.edges.push(Pending { edge, ..pending });
        Ok(())
    }

    /// A hyperedge of two ends is an edge, and any other is left out.
    fn hyperedge<'a>(&mut self, el: &At<'a>, into: &mut Building<'a>) -> Result<(), Error> {
        self.count_edge()?;
        self.data.count_unplaced(el, Domain::Hyperedge, self.notes)?;
        let mut ends = Vec::new();
        for child in el.children() {
            let child = child?;
            match child.name() {
                _ if child.space != Space::Graphml => {}
                "endpoint" => {
                    self.data.count_unplaced(&child, Domain::Endpoint, self.notes)?;
                    let way = match child.attr("type") {
                        None | Some("undir") => Way::None,
                        Some("in") => Way::In,
                        Some("out") => Way::Out,
                        Some(name) => {
                            self.notes.invalid("type", name);
                            Way::None
                        }
                    };
                    ends.push(((child.attr("node"), child.attr("port")), way));
                }
                "data" | "desc" => {}
                "graph" => self.notes.add(class::ELEMENT_UNKNOWN, "hyperedge/graph"),
                name => self.notes.add(class::ELEMENT_UNKNOWN, name),
            }
        }
        let [(first, first_way), (second, second_way)] = ends.as_slice() else {
            let first = ends.first().and_then(|(end, _)| end.0);
            self.notes.add(class::HYPEREDGE_DROPPED, el.attr("id").or(first).unwrap_or_default());
            return Ok(());
        };
        let between = if (*first_way, *second_way) == (Way::In, Way::Out) { [*second, *first] } else { [*first, *second] };
        let directed = *first_way != Way::None || *second_way != Way::None;
        into.edges.push(Pending::new(el.attr("id"), between, Some(directed), directed));
        Ok(())
    }
}

/// Reads the graphs of `root`.
pub(crate) fn read(root: &At<'_>, budget: &mut Budget, notes: &mut Notes) -> Result<Vec<Graph>, Error> {
    let keys = Keys::read(root, budget, notes)?;
    let mut walk = Walk { data: Data::new(&keys), ids: HashSet::new(), nodes: 0, edges: 0, budget, notes };
    let mut graphs = Vec::new();
    for child in root.children() {
        let child = child?;
        match child.name() {
            _ if child.space != Space::Graphml => {}
            "graph" if graphs.len() >= MAX_GRAPHS => return Err(Error::too_many(MAX_GRAPHS, "graphs")),
            "graph" => graphs.push(walk.top(&child)?),
            "key" | "data" | "desc" => {}
            name => walk.notes.add(class::ELEMENT_UNKNOWN, name),
        }
    }
    walk.data.count_unplaced(root, Domain::Root, walk.notes)?;
    if graphs.is_empty() {
        return Err(Error::not_graphml("there is no graph in the file"));
    }
    notes.count(class::GRAPHS_PAGED, u64::try_from(graphs.len().saturating_sub(1)).unwrap_or(u64::MAX));
    Ok(graphs)
}
