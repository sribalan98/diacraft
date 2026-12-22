//! The connectors of a graph's edges, after the shapes and in the order of the file.

use std::sync::Arc;

use diacraft_doc::{Connect, Shape};
use diacraft_graphml::notes::class;
use diacraft_graphml::{Edge, End, Graph, NodeLook, Path, Point};
use kurbo::BezPath;

use super::arrange::{FLOWING, Layout};
use super::nodes::Nodes;
use super::plane::{Plane, centre, inches};
use super::{Making, look, values};
use crate::draw::{Beside, EndGlue, ImportedEnd, TextExtent, imported_connector};
use crate::graphpage::arrange::Named;
use crate::graphpage::cells::{self, put};
use crate::graphpage::lettering::{self, Letters, letters_height};
use crate::graphpage::node::{self, Bundles};
use crate::graphpage::parted::parted_end;
use crate::graphpage::path::{self, Frame, append, follow_width, half_way, place_text};
use crate::graphpage::{LABEL_SPACE, Meter, NoMemory};
use crate::stencil::plain;

/// What the model holds for an edge beside its text, its values and its path, and for each point of a path.
const EDGE_BYTES: usize = 40_960;
const POINT_BYTES: usize = 2_048;

/// The setting of a path made by hand, which a route made anew does not replace.
const BY_HAND: f64 = 3.0;

/// The size class of the marks, and the mark of a directed edge the file gives none.
const MARK_SIZE: u8 = 2;
const DIRECTED: u8 = 4;

#[derive(Default)]
pub(super) struct Edges {
    pub(super) shapes: Vec<Shape>,
    pub(super) glue: Vec<Connect>,
    /// The connectors the file gives no path.
    pub(super) unrouted: Vec<u32>,
    pub(super) texts: Vec<TextExtent>,
    /// The connectors the file gives no path, by the two ends they are between.
    pub(super) bundles: Bundles,
    /// The labels of the edges from one node to another that the file gives no path.
    pub(super) names: Vec<Named>,
}

/// The path of an edge on the page, in inches, from where it leaves the outline of its source to where it meets that of its target.
struct PagePath {
    begin: P,
    points: Vec<P>,
    end: P,
}

type P = (f64, f64);

impl PagePath {
    fn middle(&self) -> Option<P> {
        let mut drawn = BezPath::new();
        drawn.move_to(self.begin);
        self.points.iter().chain([&self.end]).for_each(|point| drawn.line_to(*point));
        half_way(&drawn)
    }
}

pub(super) fn make(graph: &Graph, layout: Layout, nodes: &mut Nodes, making: &mut Making) -> Result<Edges, NoMemory> {
    let mut made = Edges::default();
    let first = u32::try_from(graph.nodes.len()).unwrap_or(u32::MAX).saturating_add(1);
    for (id, edge) in (first..).zip(&graph.edges) {
        making.meter.charge(EDGE_BYTES)?;
        let mut path = layout.plane().and_then(|plane| drawn_path(graph, edge, plane));
        let points = path.as_ref().map_or(0, |path| path.points.len());
        making.meter.charge(points.saturating_mul(POINT_BYTES))?;
        let Some(mut ends) = ends(graph, edge, nodes, path.as_ref(), making)? else { continue };
        if let Some(path) = path.as_mut() {
            keep_apart(&mut ends, path, edge.target.node, nodes, &mut making.meter)?;
        }
        let (mut connector, glue) = imported_connector(id, ends[0], ends[1]);
        let reach = dress(&mut connector, edge, path.is_some());
        values::write(&mut connector, &edge.values, &mut making.meter)?;
        let frame = Frame::between(ends[0].at, ends[1].at);
        let (label, letters) = (look::paragraphs(edge.label.as_ref()), look::letters(edge.label.as_ref()));
        lettering::write(&mut connector, &label, letters.as_ref(), &mut making.families, &mut making.meter)?;
        let mut size = (0.0, 0.0);
        if connector.text.is_some() {
            if let Some(middle) = path.as_ref().and_then(PagePath::middle) {
                place_text(&mut connector, &frame, middle, true);
            }
            lettering::set_edge_block(&mut connector);
            let letters = letters.unwrap_or(Letters::USUAL);
            size = making.ruler.size(&label, &letters);
            // The page holds the margins of the text block too: the space a node leaves round its label.
            let block = (size.0 + 2.0 * LABEL_SPACE.0, size.1 + 2.0 * LABEL_SPACE.1);
            made.texts.push(TextExtent { place: nodes.shapes.len().saturating_add(made.shapes.len()), size: block });
            if path.is_none() && edge.source.node != edge.target.node {
                made.names.push(Named { id, size: (size.0, letters_height(size.1, letters.size)), reach });
            }
        }
        draw(&mut connector, &frame, path.as_ref());
        if path.is_none() {
            made.unrouted.push(id);
            made.bundles.entry(node::between(ends)).or_default().push(Beside { id, label: size });
        }
        made.glue.extend(glue);
        made.shapes.push(connector);
    }
    Ok(made)
}

/// Keeps the two ends of a path that ends where it begins apart, so that the connector is drawn with its arrowhead: the end and the point before it move a hair along the side they meet
/// ([`parted_end`]). An end glued to a connection point would be put back on the first end's, so it gets a point of its own on `node`, where it ends now.
fn keep_apart(ends: &mut [ImportedEnd; 2], path: &mut PagePath, node: usize, nodes: &mut Nodes, meter: &mut Meter) -> Result<(), NoMemory> {
    let [from, to] = ends;
    let Some((points, end)) = parted_end(from.at, &path.points, to.at) else { return Ok(()) };
    if let EndGlue::Point { shape, .. } = to.glue {
        // A node that holds as many rows as are read of a shape keeps its two ends together.
        let Some((index, _)) = nodes.connection_apart(node, end, meter)? else { return Ok(()) };
        to.glue = EndGlue::Point { shape, index };
    }
    (path.points, path.end, to.at) = (points, end, end);
    Ok(())
}

/// The look of a node whose look says where it is, and the middle of it.
fn at(graph: &Graph, node: usize) -> Option<(NodeLook, Point)> {
    let look = graph.nodes.get(node)?.look?;
    Some((look, centre(&look.geometry?)))
}

/// The path the file gives `edge`. `None` for an edge with no path, and for a loop whose path has no point between its ends, which has nothing to go round by.
fn drawn_path(graph: &Graph, edge: &Edge, plane: &Plane) -> Option<PagePath> {
    let Path { source, target, points } = edge.look.as_ref()?.path.as_ref()?;
    if edge.source.node == edge.target.node && points.is_empty() {
        return None;
    }
    let ((from_look, from), (to_look, to)) = (at(graph, edge.source.node)?, at(graph, edge.target.node)?);
    let ports = ((from.0 + source.0, from.1 + source.1), (to.0 + target.0, to.1 + target.1));
    let begin = meets(&from_look, from, ports.0, points.first().copied().unwrap_or(ports.1));
    let end = meets(&to_look, to, ports.1, points.last().copied().unwrap_or(ports.0));
    Some(PagePath { begin: plane.on_page(begin), points: points.iter().map(|point| plane.on_page(*point)).collect(), end: plane.on_page(end) })
}

/// Where an edge from the port point `port` of a node with its middle at `middle` to `next` leaves the node's outline: an edge is drawn up to it. The port point itself when it is outside the
/// outline, or when the line does not leave it.
fn meets(look: &NodeLook, middle: Point, port: Point, next: Point) -> Point {
    let Some(geometry) = look.geometry else { return port };
    // The outline is measured from the middle of the node, with y up.
    let local = |point: Point| (point.0 - middle.0, middle.1 - point.1);
    let left = look.outline.leave((geometry.width, geometry.height), local(port), local(next));
    left.map_or(port, |(x, y)| (middle.0 + x, middle.1 - y))
}

/// The two ends of `edge`, where its path has them or on the sides of its nodes that look at each other. `None` when a node is not there.
fn ends(graph: &Graph, edge: &Edge, nodes: &mut Nodes, path: Option<&PagePath>, making: &mut Making) -> Result<Option<[ImportedEnd; 2]>, NoMemory> {
    let facing = {
        let (Some(source), Some(target)) = (nodes.places.get(edge.source.node), nodes.places.get(edge.target.node)) else { return Ok(None) };
        node::facing(source, target, edge.source.node == edge.target.node)
    };
    let offsets = edge.look.as_ref().and_then(|look| look.path.as_ref()).map(|path| (path.source, path.target)).unwrap_or_default();
    let begin = end(graph, edge.source, nodes, (path.map(|path| path.begin), facing.0, offsets.0), making)?;
    let finish = end(graph, edge.target, nodes, (path.map(|path| path.end), facing.1, offsets.1), making)?;
    Ok(begin.zip(finish).map(<[ImportedEnd; 2]>::from))
}

/// One end at the node `end` names. An end the path of the file puts elsewhere than toward the middle of its node is fixed there, so it is glued to a connection point where it meets the node; any
/// other is glued to the whole shape, and so is one that names a port.
fn end(
    graph: &Graph,
    end: End,
    nodes: &mut Nodes,
    (on_path, facing, offset): (Option<P>, P, Point),
    making: &mut Making,
) -> Result<Option<ImportedEnd>, NoMemory> {
    let Some(shape) = nodes.shapes.get(end.node).map(|shape| shape.id) else { return Ok(None) };
    if let Some(place) = on_path.filter(|_| offset != (0.0, 0.0) && !end.names_port) {
        if let Some((index, at)) = nodes.connection(end.node, place, &mut making.meter)? {
            return Ok(Some(ImportedEnd { glue: EndGlue::Point { shape, index }, at }));
        }
        // The node holds as many connection points as are read of a shape.
        making.notes.add(class::PORT_UNSUPPORTED, graph.nodes.get(end.node).map_or("", |node| &node.id));
    }
    Ok(Some(ImportedEnd { glue: EndGlue::Whole { shape }, at: on_path.unwrap_or(facing) }))
}

/// The look of a connector: its line, its marks and how it is routed. → how far in from its end the longer of its marks reaches, in inches.
fn dress(connector: &mut Shape, edge: &Edge, has_path: bool) -> f64 {
    let sheet = Arc::make_mut(&mut connector.sheet);
    let mut weight = 1.0;
    if let Some(look) = &edge.look {
        cells::line(sheet, &look::line(&look.line));
        weight = look.line.width;
    }
    let (begin, end) = edge.look.as_ref().and_then(|look| look.marks).unwrap_or((0, if edge.is_directed { DIRECTED } else { 0 }));
    let mut reach = 0.0_f64;
    for (mark, name, size) in [(begin, "BeginArrow", "BeginArrowSize"), (end, "EndArrow", "EndArrowSize")] {
        reach = reach.max(diacraft_render::line_end_reach(i64::from(mark), i64::from(MARK_SIZE), inches(weight)));
        put(sheet, name, plain(f64::from(mark)));
        put(sheet, size, plain(f64::from(MARK_SIZE)));
    }
    if edge.label.as_ref().is_some_and(|label| label.hidden) {
        put(sheet, "HideText", plain(1.0));
    }
    if has_path {
        put(sheet, "ConFixedCode", plain(BY_HAND));
    } else {
        put(sheet, "ShapeRouteStyle", plain(FLOWING.routes.0));
        put(sheet, "ConLineRouteExt", plain(FLOWING.routes.1));
    }
    reach
}

/// Draws `connector` from one end of `frame` to the other: through the points of `path`, or straight until it is routed.
fn draw(connector: &mut Shape, frame: &Frame, path: Option<&PagePath>) {
    let Some(rows) = path::rows(connector) else { return };
    append(rows, "MoveTo", (0.0, 0.0));
    for point in path.iter().flat_map(|path| &path.points) {
        append(rows, "LineTo", frame.local(*point));
    }
    append(rows, "LineTo", (frame.width, 0.0));
    follow_width(rows, frame.width);
}
