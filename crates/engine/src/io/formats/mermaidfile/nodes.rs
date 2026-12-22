//! The shapes of a flowchart's nodes, in the order the text mentions them.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Document, Shape, ShapeType, Text, TextPart};
use diacraft_mermaid::{Flowchart, Node, Outline};

use super::GAP;
use super::figures::{self, Base, Figure};
use super::look::{Look, Looks};
use crate::draw::names::{numbered, set_name};
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::lettering::{Letters, Ruler, paragraphs};
use crate::graphpage::node::{self, Place, set_size, shape_name};
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::plain;

/// What the model holds for a node beside its texts, and how often it holds them: as its name, its text and what is worked out from it.
const NODE_BYTES: usize = 65_536;
const TEXT_COPIES: usize = 4;

/// The flowchart's nodes as shapes, each in its place of the grid the layout starts from.
pub(super) struct Nodes {
    pub(super) shapes: Vec<Shape>,
    pub(super) places: Vec<Place>,
    /// Measures the labels of the links too: what it measures has one most for the whole drawing.
    pub(super) ruler: Ruler,
}

/// `label` as the text of a shape, `None` for an empty one.
pub(super) fn text(label: &str) -> Option<Arc<Text>> {
    (!label.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(label))], ..Text::default() }))
}

/// Makes the shapes of `chart`.
pub(super) fn make(doc: &mut Document, chart: &Flowchart, looks: &Looks, given: &mut Instances, meter: &mut Meter) -> Result<Nodes, Unmade> {
    let count = chart.nodes.len();
    let mut made = Nodes { shapes: Vec::with_capacity(count), places: Vec::with_capacity(count), ruler: Ruler::new() };
    let ids: HashSet<&str> = chart.nodes.iter().map(|node| node.id.as_str()).collect();
    let mut bases: HashMap<&str, Base> = HashMap::new();
    let mut sizes = Vec::with_capacity(count);
    for node in &chart.nodes {
        meter.charge(node.id.len().saturating_add(node.label.len()).saturating_mul(TEXT_COPIES).saturating_add(NODE_BYTES))?;
        let mut shape = Shape { kind: ShapeType::Shape, ..Shape::new(given.next_id()?) };
        let base = match figures::figure(node.outline) {
            Figure::Own => Base::OWN,
            Figure::Master(id, size) => {
                given.become_one(doc, meter, &mut shape, id)?;
                let theirs = shape.master.and_then(|master| doc.master(master)).and_then(|master| master.shapes.get(0)).ok_or(NoMemory)?;
                let base = *bases.entry(id).or_insert_with(|| Base::of(theirs));
                Base { size: size.unwrap_or(base.size), ..base }
            }
        };
        let look = looks.together(&node.styles);
        let size = base.round(node.outline, shown_size(node, &look, &mut made.ruler));
        dress(&mut shape, node, &look, &base, size);
        name(&mut shape, node, &ids);
        made.shapes.push(shape);
        sizes.push(size);
    }
    for ((shape, size), centre) in made.shapes.iter_mut().zip(&sizes).zip(node::grid(&sizes, (GAP, GAP))) {
        node::pin(shape, centre);
        made.places.push(Place { centre, size: *size });
    }
    Ok(made)
}

/// The size of the label that `node` shows, nothing for one that shows none.
fn shown_size(node: &Node, look: &Look, ruler: &mut Ruler) -> (f64, f64) {
    if node.label.is_empty() || node.outline == Outline::FilledCircle {
        return (0.0, 0.0);
    }
    let letters = Letters { size: look.letters(), style: look.letter_style(), ..Letters::USUAL };
    ruler.size(&paragraphs(&node.label), &letters)
}

/// Gives `shape` the size, the outline and the text of `node`, and its `look`.
fn dress(shape: &mut Shape, node: &Node, look: &Look, base: &Base, size: (f64, f64)) {
    if shape.master.is_none() {
        shape.sheet = Arc::new(node::sheet(size));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    if shape.master.is_none() {
        for section in figures::geometry(node.outline, size).into_iter().chain([node::sides(size)]) {
            sheet.push_section(Arc::new(section));
        }
    } else {
        set_size(sheet, size);
    }
    if !base.is_placeable {
        put(sheet, "ObjType", plain(1.0));
    }
    match node.outline {
        Outline::Text => ["LinePattern", "FillPattern"].into_iter().for_each(|cell| put(sheet, cell, plain(0.0))),
        Outline::FilledCircle => {
            // Filled in the colour of its line, whatever that becomes. The value is worked out with the page.
            put(sheet, "FillForegnd", Cell::with_formula("LineColor", None));
            put(sheet, "FillPattern", plain(1.0));
            put(sheet, "HideText", plain(1.0));
        }
        _ => {}
    }
    look.write_fill(sheet);
    look.write_line(sheet);
    look.write_letters(sheet, base.letters);
    shape.text = text(&node.label);
}

/// Calls `shape` by the id of `node`. An id that no shape can have leaves the name of its master, with the shape's number after it where another node has that for its id.
fn name(shape: &mut Shape, node: &Node, ids: &HashSet<&str>) {
    if let Some(name) = shape_name(&node.id) {
        set_name(shape, name);
    } else if let Some(theirs) = shape.name.clone().filter(|name| ids.contains(&**name)) {
        set_name(shape, numbered(&theirs, shape.id));
    }
}
