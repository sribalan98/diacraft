//! What of the connectors the arranging works on.

use super::super::LABEL_SPACE;
use super::super::cells::put;
use crate::draw::{self, Beside, TextExtent};
use crate::stencil::number_text;
use diacraft_doc::{Cell, Document, Shape, ShapeList, Value};
use std::collections::HashSet;
use std::sync::Arc;

/// The part of the way between its ends that an edge beside another one runs on its own line: it leaves the first quarter for its bend, and the last (`draw::set_beside`).
const OWN_LINE: f64 = 0.5;

/// What of the connectors the arranging works on.
#[derive(Default)]
pub(crate) struct Drawn {
    /// The connectors the file gives no path.
    pub(crate) unrouted: Vec<u32>,
    pub(crate) texts: Vec<TextExtent>,
    /// The connectors to draw beside each other.
    pub(crate) bundles: Vec<Vec<Beside>>,
    /// The labels of the connectors from one node to another that the file gives no path.
    pub(crate) names: Vec<Named>,
}

/// A connector with a label, and what the label needs room for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Named {
    pub(crate) id: u32,
    /// The width of the label's lines and the height of their letters, from the top of the first line's to the foot of the last's, in inches.
    pub(crate) size: (f64, f64),
    /// How far in from its end the longer of the connector's marks reaches, in inches.
    pub(crate) reach: f64,
}

impl Drawn {
    /// The least space between two ranks in which every label fits: `level` says whether the ranks follow each other across the page, where the width of a label counts, or up and down it,
    /// where its height does. A label stands in the middle of its edge, so both ends leave it the room of the longer mark. An edge beside another has its label on its own line, and the
    /// edge they are beside has it between their bends.
    pub(crate) fn way(&self, level: bool) -> f64 {
        let beside: HashSet<u32> = self.bundles.iter().flatten().map(|one| one.id).collect();
        let need = |name: &Named| {
            let along = if level { name.size.0 + 2.0 * LABEL_SPACE.0 } else { name.size.1 };
            let between_marks = along + 2.0 * name.reach;
            if beside.contains(&name.id) { between_marks.max(along / OWN_LINE) } else { between_marks }
        };
        self.names.iter().map(need).fold(0.0, f64::max)
    }
}

/// Moves what `page` shows, the labels of the connectors included, to where the fit of the page wants it, before its values are worked out: the fit then has no shape to carry, which it does
/// for so many shapes only and beside the shapes as they were. `margin` is the white space the fit leaves round the drawing. A page the fit will refuse is left as it is.
pub(crate) fn to_margins(doc: &mut Document, page: u32, drawn: &Drawn, margin: f64) {
    let round = draw::texts_box(doc, page, &drawn.texts);
    let Ok(Some(plan)) = draw::plan_around(doc, page, None, round, Some(margin)) else { return };
    let Some(held) = draw::page_mut(doc, page) else { return };
    let shapes: Vec<Arc<Shape>> = held.shapes.iter().map(|shape| moved(shape, plan.moved)).collect();
    held.shapes = ShapeList::from_vec(shapes);
}

/// `shape` at the top of a page, `by` from where it is. What a formula gives keeps its formula, and holds what that will give once everything has moved.
fn moved(shape: &Arc<Shape>, by: (f64, f64)) -> Arc<Shape> {
    let mut shape = Shape::clone(shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, by) in [("PinX", by.0), ("BeginX", by.0), ("EndX", by.0), ("PinY", by.1), ("BeginY", by.1), ("EndY", by.1)] {
        let Some(cell) = sheet.cell(name) else { continue };
        if let Some(number) = cell.value.as_ref().and_then(Value::number) {
            let cell = Cell { value: Some(Value::from_text(&number_text(number + by))), ..cell.clone() };
            put(sheet, name, cell);
        }
    }
    Arc::new(shape)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/graphpage/arrange/drawn/tests.rs"]
mod tests;
