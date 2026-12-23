//! The shapes of a graph's nodes, in the order of the file: a group before its members.

use std::sync::Arc;

use diacraft_doc::{Cell, Section, SectionKey, Shape, ShapeType, Value};
use diacraft_graphml::{CORNER_RADIUS, Graph, Level, Node, NodeLook, Outline};

use super::arrange::{FLOWING, Layout};
use super::plane::inches;
use super::{Making, look, nest, values};
use crate::draw::TextExtent;
use crate::draw::conn_points::MAX_CONNECTION_ROWS_READ;
use crate::graphpage::cells::{self, paint, put};
use crate::graphpage::lettering;
use crate::graphpage::node::{self, Place, SIDES, point_row, shape_name};
use crate::graphpage::parted::APART;
use crate::graphpage::{LABEL_SPACE, Meter, NoMemory};
use crate::stencil::{ellipse_row, flagged_section, length, length_formula, plain, row, share};

/// What the model holds for a node beside its text and its values, its name counted once more.
const NODE_BYTES: usize = 40_960;

/// What it holds for a connection point beside the four every shape has.
const POINT_BYTES: usize = 3_072;

/// The least size of a node the file gives none, in inches.
const LEAST: P = (0.75, 0.5);

/// How near two places are one connection point, in the file's units.
const ONE_POINT: f64 = 0.5;

/// The graph's nodes as shapes.
pub(super) struct Nodes {
    pub(super) shapes: Vec<Shape>,
    pub(super) places: Vec<Place>,
    /// The labels that may be larger than their shapes.
    pub(super) texts: Vec<TextExtent>,
    /// Where the connection points of each node past its four are on the page, in the order of their rows.
    points: Vec<Vec<P>>,
}

type P = (f64, f64);

/// A connection point of a shape: the `IX` of its row and where it is on the page.
pub(super) type Joint = (u32, P);

impl Nodes {
    /// The connection point of node `at` at the place `on_page`: the nearest row it has there, or a new one. `None` when it has none there and holds as many rows as are read of a shape.
    pub(super) fn connection(&mut self, at: usize, on_page: P, meter: &mut Meter) -> Result<Option<Joint>, NoMemory> {
        self.point_within(at, on_page, inches(ONE_POINT), meter)
    }

    /// A connection point at `on_page` itself, beside one that is there: for the second end of a path that ends where it begins, as two ends glued to one point close the connector.
    /// The next such end at the same place takes the same point.
    pub(super) fn connection_apart(&mut self, at: usize, on_page: P, meter: &mut Meter) -> Result<Option<Joint>, NoMemory> {
        self.point_within(at, on_page, APART / 4.0, meter)
    }

    /// The nearest row node `at` has within `reach` of `on_page`, or a new one there.
    fn point_within(&mut self, at: usize, on_page: P, reach: f64, meter: &mut Meter) -> Result<Option<Joint>, NoMemory> {
        let (Some(place), Some(points), Some(shape)) = (self.places.get(at), self.points.get_mut(at), self.shapes.get_mut(at)) else {
            return Ok(None);
        };
        let away = |point: &P| (point.0 - on_page.0).hypot(point.1 - on_page.1);
        let held = SIDES.iter().map(|(share, _)| place.at(*share)).chain(points.iter().copied());
        let nearest = (0_u32..).zip(held).min_by(|(_, a), (_, b)| away(a).total_cmp(&away(b)));
        if let Some((ix, point)) = nearest.filter(|(_, point)| away(point) <= reach) {
            return Ok(Some((ix, point)));
        }
        let rows = SIDES.len().saturating_add(points.len());
        if rows >= MAX_CONNECTION_ROWS_READ {
            return Ok(None);
        }
        meter.charge(POINT_BYTES)?;
        let within = |at: f64, centre: f64, size: f64| (at - centre) / size + 0.5;
        let share = (within(on_page.0, place.centre.0, place.size.0), within(on_page.1, place.centre.1, place.size.1));
        let ix = u32::try_from(rows).unwrap_or(u32::MAX);
        let Ok(section) = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new("Connection", None)) else { return Ok(None) };
        section.append_row(point_row(ix, share, way_out(share), place.size));
        points.push(on_page);
        Ok(Some((ix, on_page)))
    }
}

/// The way out of a box at `share` of it: across the side the place is on, and none for a place on no side.
fn way_out(share: P) -> P {
    const ON_SIDE: f64 = 1.0e-6;
    let out = |share: f64| {
        if share <= ON_SIDE {
            -1.0
        } else if share >= 1.0 - ON_SIDE {
            1.0
        } else {
            0.0
        }
    };
    (out(share.0), out(share.1))
}

/// Makes the shapes where `layout` has them.
pub(super) fn make(graph: &Graph, layout: Layout, making: &mut Making) -> Result<Nodes, NoMemory> {
    let count = graph.nodes.len();
    let sizes: Vec<P> = graph.nodes.iter().map(|node| size(node, layout, making)).collect();
    let places = match layout {
        Layout::File(plane) => graph.nodes.iter().filter_map(|node| Some(plane.place(&node.look?.geometry?))).collect(),
        Layout::Made => node::grid(&sizes, FLOWING.gaps).into_iter().zip(sizes).map(|(centre, size)| Place { centre, size }).collect(),
        Layout::Nested => nest::place(graph, &sizes),
    };
    let mut made = Nodes { shapes: Vec::with_capacity(count), places, texts: Vec::new(), points: vec![Vec::new(); count] };
    for ((id, node), place) in (1_u32..).zip(&graph.nodes).zip(&made.places) {
        making.meter.charge(NODE_BYTES.saturating_add(node.id.len()))?;
        let mut shape = shape(id, node, place.size);
        node::pin(&mut shape, place.centre);
        values::write(&mut shape, &node.values, &mut making.meter)?;
        if let Some(name) = shape_name(&node.id) {
            crate::draw::names::set_name(&mut shape, name);
        }
        let letters = look::letters(node.label.as_ref());
        let paragraphs = look::paragraphs(node.label.as_ref());
        lettering::write(&mut shape, &paragraphs, letters.as_ref(), &mut making.families, &mut making.meter)?;
        if let Some((label, letters)) = node.label.as_ref().zip(letters) {
            let text = with_space(making.ruler.size(&paragraphs, &letters));
            if !label.wraps {
                lettering::keep_lines(&mut shape);
            }
            if let Some(middle) = label.middle {
                place_label(&mut shape, node, middle, place.size);
            }
            if !label.wraps || label.middle.is_some() {
                made.texts.push(TextExtent { place: made.shapes.len(), size: (if label.wraps { place.size.0 } else { text.0 }, text.1) });
            }
        }
        made.shapes.push(shape);
    }
    Ok(made)
}

/// The size of a node: the file's, or what holds its label with the space a node leaves round it. A group that is laid out anew grows from that to hold its members.
fn size(node: &Node, layout: Layout, making: &mut Making) -> P {
    let grows = node.is_group && layout == Layout::Nested;
    if let Some(geometry) = node.look.and_then(|look| look.geometry).filter(|_| !grows) {
        return (inches(geometry.width), inches(geometry.height));
    }
    let letters = look::letters(node.label.as_ref()).unwrap_or(lettering::Letters::USUAL);
    let (width, height) = with_space(making.ruler.size(&look::paragraphs(node.label.as_ref()), &letters));
    (LEAST.0.max(width), LEAST.1.max(height))
}

/// Whether the file puts the label of `node` at a place of its own.
fn is_placed(node: &Node) -> bool {
    node.label.as_ref().is_some_and(|label| label.middle.is_some())
}

/// Puts the middle of the text of `shape`, which is of `size` inches, at `middle` from that of its node. A text whose lines are not broken has a block as wide as it is.
fn place_label(shape: &mut Shape, node: &Node, middle: P, size: P) {
    let Some(geometry) = node.look.and_then(|look| look.geometry) else { return };
    let sheet = Arc::make_mut(&mut shape.sheet);
    if sheet.cell("TxtWidth").is_some() {
        put(sheet, "TxtWidth", length_formula("TEXTWIDTH(TheText)", size.0));
    }
    put(sheet, "TxtPinX", share("Width", 0.5 + middle.0 / geometry.width, size.0));
    put(sheet, "TxtPinY", share("Height", 0.5 - middle.1 / geometry.height, size.1));
}

/// The size of a label with the space that is kept round it.
fn with_space(label: P) -> P {
    (label.0 + 2.0 * LABEL_SPACE.0, label.1 + 2.0 * LABEL_SPACE.1)
}

/// The shape numbered `id` with the look of its node, in a box of `size`, not placed yet. A node the file gives no look is drawn as a new shape is.
fn shape(id: u32, node: &Node, size: P) -> Shape {
    let mut sheet = node::sheet(size);
    if node.is_group {
        // A frame is no obstacle to the connectors of its members.
        sheet.cells.remove(&diacraft_doc::CellName::new("ObjType"));
    }
    if let Some(NodeLook { outline, fill, line, .. }) = &node.look {
        cells::line(&mut sheet, &look::line(line));
        put(&mut sheet, "FillPattern", plain(if fill.is_some() { 1.0 } else { 0.0 }));
        if let Some(fill) = fill {
            paint(&mut sheet, ("FillForegnd", "FillForegndTrans"), *fill);
        }
        if *outline == Outline::Rounded {
            put(&mut sheet, "Rounding", length(inches(CORNER_RADIUS)));
        }
    }
    // The label of a frame is its heading, so it stands at the top unless the file puts it elsewhere.
    let level = node.label.as_ref().and_then(|label| label.level).or((node.is_group && !is_placed(node)).then_some(Level::Top));
    if let Some(level) = level.or(node.look.map(|_| Level::Middle)) {
        let code = match level {
            Level::Top => 0.0,
            Level::Middle => 1.0,
            Level::Bottom => 2.0,
        };
        put(&mut sheet, "VerticalAlign", plain(code));
    }
    if let Some(label) = &node.label {
        if label.hidden {
            put(&mut sheet, "HideText", plain(1.0));
        }
        if let Some(colour) = label.background {
            put(&mut sheet, "TextBkgnd", Cell::constant(Value::from_text(&format!("#{}", colour.hex()))));
        }
    }
    sheet.push_section(Arc::new(geometry(node.look.map(|look| look.outline).unwrap_or_default(), size)));
    sheet.push_section(Arc::new(node::sides(size)));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The outline of a shape as its `Geometry` section.
fn geometry(outline: Outline, (w, h): P) -> Section {
    let mut section = flagged_section(0, true);
    let corners = outline.corners();
    if corners.is_empty() {
        section.rows.push(ellipse_row(1, w, h));
        return section;
    }
    for (ix, (x, y)) in (1_u32..).zip(corners.iter().chain(corners.first())) {
        let kind = if ix == 1 { "MoveTo" } else { "LineTo" };
        section.rows.push(row(ix, Some(kind), vec![("X", share("Width", *x, w)), ("Y", share("Height", *y, h))]));
    }
    section
}
