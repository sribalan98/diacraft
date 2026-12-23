//! The shapes of a page: an instance of its master for each element, with its size, its name and the Shape Data that says what it is.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_bpmn::Notes;
use diacraft_bpmn::model::{End, Kind, Node, Page};
use diacraft_bpmn::notes::class;
use diacraft_doc::{CellAddr, Document, Lookup, RowKey, Shape, ShapeList, ShapeType, Sheet, Text, TextPart};
use diacraft_sheetxml::model::SharedUnits;

use super::grid::Frames;
use super::pools::common;
use super::rows::{self, Datum, Rows};
use crate::draw::page_mut;
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::node::set_size;
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::{MasterSpec, attach_members, drops_as_group, length, plain};

/// What the model holds for a shape with its members beside its texts, by how many members its figure has: an activity holds one for each of its marks.
const ACTIVITY_BYTES: usize = 524_288;
const EVENT_BYTES: usize = 458_752;
const NODE_BYTES: usize = 163_840;

/// What it holds for each further shape of the same figure and size, whose members have the geometry of the first: the members themselves, and their places in the shape.
const ACTIVITY_OWN_BYTES: usize = 32_768;
const EVENT_OWN_BYTES: usize = 24_576;
const NODE_OWN_BYTES: usize = 24_576;

/// How often the model holds each text of a shape: as its name, its Shape Data and what is worked out from them.
const TEXT_COPIES: usize = 4;

/// Charges `meter` for all the shapes of `page`, before one of them is made.
pub(super) fn charge(page: &Page, frames: &Frames, meter: &mut Meter) -> Result<(), NoMemory> {
    let mut figures: HashSet<(&str, [u64; 2])> = HashSet::new();
    page.nodes.iter().zip(&frames.nodes).try_for_each(|(node, frame)| {
        let is_first = figures.insert((rows::master(node), [frame.size.0.to_bits(), frame.size.1.to_bits()]));
        meter.charge(bytes(node, is_first))
    })
}

/// Puts the shapes of `page` on the page `id`, each where `frames` says. → their `ID`s, in the order of the page's list. [`charge`] has charged for them.
///
/// Each is made while the page holds nothing else, so that what is asked of the page does not grow with it, and nothing is worked out before the page is whole. What a shape has like one before
/// it is one allocation, so that the page never holds the geometry of a figure for each of its shapes.
pub(super) fn make(
    doc: &mut Document,
    id: u32,
    page: &Page,
    frames: &Frames,
    given: &mut Instances,
    (meter, notes): (&mut Meter, &mut Notes),
) -> Result<Vec<u32>, Unmade> {
    let glued: HashSet<usize> =
        page.links.iter().flat_map(|link| [link.from, link.to]).filter_map(|end| if let End::Node(node) = end { Some(node) } else { None }).collect();
    let mut all = take(doc, id)?;
    let mut units = SharedUnits::default();
    let mut made = Vec::with_capacity(page.nodes.len());
    for (at, node) in page.nodes.iter().enumerate() {
        let (frame, is_usual) = frames.nodes.get(at).zip(frames.is_usual.get(at)).ok_or(NoMemory)?;
        let mut shape = Shape::new(given.next_id()?);
        shape.kind = ShapeType::Shape;
        let master = given.become_one(doc, meter, &mut shape, rows::master(node))?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        put(sheet, "PinX", length(frame.centre.0));
        put(sheet, "PinY", length(frame.centre.1));
        // The master is one to one, as the page is, and the instance is measured here.
        if !is_usual {
            set_size(sheet, frame.size);
        }
        if glued.contains(&at) && matches!(node.kind, Kind::Store | Kind::Message) {
            // A shape a connector is glued to is one a route goes round.
            put(sheet, "ObjType", plain(1.0));
        }
        let theirs = shape.master.and_then(|master| doc.master(master)).and_then(|master| master.shapes.get(0)).ok_or(NoMemory)?;
        rows::write(sheet, &describe(node, &theirs.sheet, notes));
        made.push(shape.id);
        let mut shape = with_members(doc, id, shape, master, given)?;
        set_text(Arc::make_mut(&mut shape), &node.label.text, matches!(node.kind, Kind::Annotation));
        units.share(&mut shape);
        all.push(shape);
    }
    page_mut(doc, id).ok_or(NoMemory)?.shapes = ShapeList::from_vec(all);
    Ok(made)
}

/// Takes the shapes off the page `id`.
fn take(doc: &mut Document, id: u32) -> Result<Vec<Arc<Shape>>, NoMemory> {
    let held = std::mem::take(&mut page_mut(doc, id).ok_or(NoMemory)?.shapes);
    Ok(held.iter().cloned().collect())
}

/// `shape`, an instance of `master`, with a member for each the master has, as a drop on the empty page `id` lists them.
fn with_members(doc: &mut Document, id: u32, shape: Shape, master: &MasterSpec, given: &mut Instances) -> Result<Arc<Shape>, Unmade> {
    if !drops_as_group(master, given.units()) {
        return Ok(Arc::new(shape));
    }
    let (shape_id, of) = (shape.id, shape.master.ok_or(NoMemory)?);
    page_mut(doc, id).ok_or(NoMemory)?.push_shape(Arc::new(shape));
    if let Some(highest) = attach_members(doc, id, shape_id, of, shape_id).map_err(Unmade::Master)? {
        given.took(highest);
    }
    Ok(take(doc, id)?.pop().ok_or(NoMemory)?)
}

/// What the shape of `node` is charged, the first of its figure and size or a further one.
fn bytes(node: &Node, is_first: bool) -> usize {
    let label = &node.label;
    let figure = match node.kind {
        Kind::Activity { .. } if is_first => ACTIVITY_BYTES,
        Kind::Activity { .. } => ACTIVITY_OWN_BYTES,
        Kind::Event { .. } if is_first => EVENT_BYTES,
        Kind::Event { .. } => EVENT_OWN_BYTES,
        _ if is_first => NODE_BYTES,
        _ => NODE_OWN_BYTES,
    };
    let script = if let Kind::Activity { form: diacraft_bpmn::model::Form::Task { script, .. }, .. } = &node.kind { script.len() } else { 0 };
    let texts = [&label.id, &label.name, &label.documentation, &label.text].iter().map(|text| text.len()).fold(script, usize::saturating_add);
    figure.saturating_add(texts.saturating_mul(TEXT_COPIES))
}

/// The Shape Data of `node`, an instance of a master whose shape has the sheet `master`. A trigger the master's list has no word for is left out and counted.
fn describe<'a>(node: &'a Node, master: &Sheet, notes: &mut Notes) -> Rows<'a> {
    let mut rows = common(&node.label);
    for (row, datum) in rows::of_node(node) {
        match &datum {
            Datum::Text(word) if !takes(master, row, word) => {
                if row == rows::TRIGGER {
                    notes.add(class::EVENT_DEFINITION_UNSUPPORTED, &format!("{}: {word}", node.label.id));
                }
            }
            _ => rows.push((row, datum)),
        }
    }
    rows
}

/// Whether the Shape Data of a master has a row called `row` that takes `text`: a word of the row's list, or anything where the row has none. The list is the master's in the drawing, the
/// one place that has it: what the catalogue says of a master has no rows.
fn takes(master: &Sheet, row: &str, text: &str) -> bool {
    let found = |cell: &str| master.lookup(&CellAddr::in_row("Property", None, RowKey::name(row), cell));
    let words = match found("Format") {
        Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text()).unwrap_or_default(),
        Lookup::Missing | Lookup::Deleted => return matches!(found("Value"), Lookup::Found(_)),
    };
    words.is_empty() || words.split(';').any(|word| word == text)
}

/// Gives `shape` the text `text`, where typing on it puts one: in the last member of a figure made of members, which is its name, or in the shape itself. `clears` is whether an empty text
/// takes the place of the one the master has.
fn set_text(shape: &mut Shape, text: &str, clears: bool) {
    if text.is_empty() && !clears {
        return;
    }
    let parts = if text.is_empty() { Vec::new() } else { vec![TextPart::Chars(Arc::from(text))] };
    let text = Some(Arc::new(Text { parts, ..Text::default() }));
    let last = shape.children.len().checked_sub(1);
    match last.and_then(|last| shape.children.get_mut(last)) {
        Some(name) => Arc::make_mut(name).text = text,
        None => shape.text = text,
    }
}
