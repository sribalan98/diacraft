//! The shapes of a graph's nodes, in the order the file mentions them.

use std::sync::Arc;

use diacraft_doc::{Cell, Section, SectionKey, Shape, ShapeType, Value};
use diacraft_dot::look::{GraphLook, NodeLook, Outline, VAlign};
use diacraft_dot::{Compass, Graph, Notes};

use super::look::{letters, line, paragraphs};
use crate::draw::conn_points::MAX_CONNECTION_ROWS_READ;
use crate::graphpage::cells::{self, paint, put};
use crate::graphpage::lettering::{self, Families, Ruler};
use crate::graphpage::node::{self, Place, SIDES, point_row, shape_name};
use crate::graphpage::parted::APART;
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::{ellipse_row, flagged_section, number_text, plain, row, share};

/// What the model holds for a node beside its text, its name counted once more.
const NODE_BYTES: usize = 40_960;

/// What it holds for a connection point beside the four every shape has.
const POINT_BYTES: usize = 3_072;

/// What a row past a node's four is for.
#[derive(Clone, Copy)]
enum Extra {
    /// A port the file names.
    Port(Compass),
    /// The second end of a loop whose first end is at a port, by where it is on the page.
    Apart((f64, f64)),
}

/// The graph's nodes as shapes.
pub(super) struct Nodes {
    pub(super) shapes: Vec<Shape>,
    pub(super) places: Vec<Place>,
    /// The rows of each node past its four, in their order.
    extra: Vec<Vec<Extra>>,
    /// The compass points that are ports of a node by name, for each node.
    pub(super) ports: Vec<Vec<&'static str>>,
    pub(super) families: Families,
    pub(super) ruler: Ruler,
}

/// A connection point of a shape: the `IX` of its row and where it is on the page.
type Joint = (u32, (f64, f64));

impl Nodes {
    /// The connection point of node `node` at `point`: its row, made the first time a corner is asked for, and where it is on the page.
    pub(super) fn connection(&mut self, node: usize, point: Compass, meter: &mut Meter) -> Result<Option<Joint>, NoMemory> {
        let (Some(place), Some(extra), Some(shape)) = (self.places.get(node), self.extra.get_mut(node), self.shapes.get_mut(node)) else {
            return Ok(None);
        };
        let (at, side) = compass(point);
        if let Some(row) = side {
            return Ok(Some((row, place.at(at))));
        }
        let held = extra.iter().position(|row| matches!(row, Extra::Port(port) if *port == point));
        let corner = held.unwrap_or(extra.len());
        let ix = u32::try_from(corner.saturating_add(SIDES.len())).unwrap_or(u32::MAX);
        if held.is_none() {
            meter.charge(POINT_BYTES)?;
            let out = (at.0 * 2.0 - 1.0, at.1 * 2.0 - 1.0);
            if let Ok(section) = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new("Connection", None)) {
                section.append_row(point_row(ix, at, out, place.size));
                extra.push(Extra::Port(point));
            }
        }
        Ok(Some((ix, place.at(at))))
    }

    /// A connection point of its own at `on_page` on node `node`, a hair from a port: two ends glued to one point close the connector. The next such end at the same place takes the
    /// same point. `None` when the node holds as many rows as are read of a shape.
    pub(super) fn connection_apart(&mut self, node: usize, on_page: (f64, f64), meter: &mut Meter) -> Result<Option<Joint>, NoMemory> {
        let (Some(place), Some(extra), Some(shape)) = (self.places.get(node), self.extra.get_mut(node), self.shapes.get_mut(node)) else {
            return Ok(None);
        };
        let held = extra.iter().position(|row| matches!(row, Extra::Apart(at) if (at.0 - on_page.0).hypot(at.1 - on_page.1) < APART / 4.0));
        let rows = SIDES.len().saturating_add(held.unwrap_or(extra.len()));
        let ix = u32::try_from(rows).unwrap_or(u32::MAX);
        if held.is_none() {
            if rows >= MAX_CONNECTION_ROWS_READ {
                return Ok(None);
            }
            meter.charge(POINT_BYTES)?;
            let share = ((on_page.0 - place.centre.0) / place.size.0 + 0.5, (on_page.1 - place.centre.1) / place.size.1 + 0.5);
            let Ok(section) = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new("Connection", None)) else { return Ok(None) };
            section.append_row(point_row(ix, share, (share.0 * 2.0 - 1.0, share.1 * 2.0 - 1.0), place.size));
            extra.push(Extra::Apart(on_page));
        }
        Ok(Some((ix, on_page)))
    }
}

/// The place of a compass point in shares of the box, y up, and the row of the four it is when it is the middle of a side.
fn compass(point: Compass) -> ((f64, f64), Option<u32>) {
    match point {
        Compass::North => ((0.5, 1.0), Some(0)),
        Compass::West => ((0.0, 0.5), Some(1)),
        Compass::South => ((0.5, 0.0), Some(2)),
        Compass::East => ((1.0, 0.5), Some(3)),
        Compass::NorthEast => ((1.0, 1.0), None),
        Compass::SouthEast => ((1.0, 0.0), None),
        Compass::SouthWest => ((0.0, 0.0), None),
        Compass::NorthWest => ((0.0, 1.0), None),
        Compass::Any => ((0.5, 0.5), None),
    }
}

/// The outline of a shape as its `Geometry` section.
fn geometry(outline: Outline, (w, h): (f64, f64)) -> Section {
    let mut section = flagged_section(0, true);
    let corners: &[(f64, f64)] = match outline {
        Outline::Ellipse => {
            section.rows.push(ellipse_row(1, w, h));
            return section;
        }
        Outline::Box => &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)],
        Outline::Diamond => &[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.5, 0.0)],
    };
    for (ix, (x, y)) in (1_u32..).zip(corners) {
        let kind = if ix == 1 { "MoveTo" } else { "LineTo" };
        section.rows.push(row(ix, Some(kind), vec![("X", share("Width", *x, w)), ("Y", share("Height", *y, h))]));
    }
    section
}

/// Makes the shapes, placed where the file's layout has them or, with none, in a grid the layout starts from.
pub(super) fn make(graph: &Graph, look: &GraphLook, meter: &mut Meter, notes: &mut Notes) -> Result<Nodes, NoMemory> {
    let count = graph.nodes.len();
    let mut made = Nodes {
        shapes: Vec::with_capacity(count),
        places: Vec::with_capacity(count),
        extra: Vec::with_capacity(count),
        ports: Vec::with_capacity(count),
        families: Families::new(),
        ruler: Ruler::new(),
    };
    for (id, node) in (1_u32..).zip(&graph.nodes) {
        meter.charge(NODE_BYTES.saturating_add(node.name.len()))?;
        let node_look = NodeLook::read(graph, node, look.layout.is_some(), notes);
        let (label, letters) = (paragraphs(&node_look.label), letters(&node_look.letters));
        let size = if node_look.grows() { node_look.grown(made.ruler.size(&label, &letters)) } else { node_look.size };
        let mut shape = shape(id, &node_look, size);
        if let Some(name) = shape_name(&node.name) {
            crate::draw::names::set_name(&mut shape, name);
        }
        lettering::write(&mut shape, &label, Some(&letters), &mut made.families, meter)?;
        made.shapes.push(shape);
        made.places.push(Place { centre: (0.0, 0.0), size });
        made.extra.push(Vec::new());
        made.ports.push(node_look.ports().to_vec());
    }
    place(&mut made, look);
    Ok(made)
}

/// The shape numbered `id` with the look of its node, in a box of `size`, not placed yet.
fn shape(id: u32, look: &NodeLook, size: (f64, f64)) -> Shape {
    let mut sheet = node::sheet(size);
    cells::line(&mut sheet, &line(&look.line, true));
    put(&mut sheet, "FillPattern", plain(if look.fill.is_some() { 1.0 } else { 0.0 }));
    if let Some(fill) = look.fill {
        paint(&mut sheet, ("FillForegnd", "FillForegndTrans"), fill);
    }
    if look.rounded {
        let radius = Value::from_text(&number_text(size.0.min(size.1) * 0.25));
        put(&mut sheet, "Rounding", Cell::with_formula("MIN(Width,Height)*0.25", Some(radius)).with_unit("IN"));
    }
    if look.hidden {
        put(&mut sheet, "HideText", plain(1.0));
    }
    let valign = match look.valign {
        VAlign::Top => 0.0,
        VAlign::Middle => 1.0,
        VAlign::Bottom => 2.0,
    };
    put(&mut sheet, "VerticalAlign", plain(valign));
    sheet.push_section(Arc::new(geometry(look.outline, size)));
    sheet.push_section(Arc::new(node::sides(size)));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// Puts every node at its centre: the file's, or its place in a grid read as a page is.
fn place(made: &mut Nodes, look: &GraphLook) {
    let sizes: Vec<(f64, f64)> = made.places.iter().map(|place| place.size).collect();
    let grid = node::grid(&sizes, look.gaps);
    for (at, ((place, shape), in_grid)) in made.places.iter_mut().zip(&mut made.shapes).zip(grid).enumerate() {
        place.centre = look.layout.as_ref().and_then(|layout| layout.centre(at)).unwrap_or(in_grid);
        node::pin(shape, place.centre);
    }
}
