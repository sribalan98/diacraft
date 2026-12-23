//! Label shapes: a shape that is only a text, and whose place follows one other shape by formula, is that shape's text, as the open of a scene makes of a text in its container.

use std::collections::HashMap;
use std::rc::Rc;

use diacraft_doc::{Shape, ShapeRef, ShapeType};

use super::form::Form;
use super::{Item, Key, Mapper};
use crate::draw::diagram_copy::shape::Node;
use crate::draw::remap::sheet_refs;

/// The longest formula of a pin that is looked at, in bytes.
const MAX_FORMULA: usize = 4_096;

impl<'d> Mapper<'_, 'd> {
    /// Finds the label of each box and arrow that has no text of its own: the first in the order of the page whose place is in the box, or on an arrow anywhere. Two labels of one shape do not
    /// both fit in it, and a caption beside a box is no text in it: they stay texts of their own.
    pub(super) fn find_labels(&mut self) {
        let items = Rc::clone(&self.items);
        let mut labels: HashMap<Key, usize> = HashMap::new();
        for (at, item) in items.iter().enumerate() {
            let Some(owner) = item.key.and(self.owner_of_label(&item.node, item.shape)).map(|id| (item.sheet, id)) else { continue };
            let Some(held) = self.at.get(&owner).and_then(|at| items.get(*at)) else { continue };
            if !labels.contains_key(&owner) && !self.shows_text(&held.node) && self.holds_a_label(held, item) {
                labels.insert(owner, at);
            }
        }
        self.with_their_owner = labels.values().filter_map(|at| items.get(*at)?.key).collect();
        self.labels = labels;
    }

    /// The shape whose label the shape at `at` is, by its `ID`.
    pub(super) fn labelled_by(&self, at: &ShapeRef) -> Option<u32> {
        let shape = self.reader.resolver().shape(at)?;
        self.owner_of_label(&Node::of(at.clone()), shape)
    }

    /// The `ID` of the one shape that the place of this one follows, when this one is only a text.
    fn owner_of_label(&self, node: &Node, shape: &Shape) -> Option<u32> {
        let owner = followed(node, shape)?;
        let sheet = node.sheet();
        let only_a_text = shape.kind == ShapeType::Shape
            && shape.children.is_empty()
            && shape.foreign.is_none()
            && !self.reader.is_one_d(&sheet)
            && self.shows_text(node)
            && matches!(self.form(0, node, false), Form::Nothing);
        only_a_text.then_some(owner)
    }

    /// Whether the element of `owner` takes the label `label`.
    fn holds_a_label(&mut self, owner: &Item<'d>, label: &Item<'d>) -> bool {
        match self.form(owner.sheet, &owner.node, self.shows_foreign(&owner.node, owner.shape)) {
            Form::Box { .. } => {
                let (place, label) = (self.place(owner.sheet, &owner.node), self.place(label.sheet, &label.node));
                let middle = |place: &diacraft_scenejson::write::Place| [place.x + place.width / 2.0, place.y + place.height / 2.0];
                let ([x, y], [from_x, from_y]) = (middle(&label), middle(&place));
                let (sin, cos) = place.angle.sin_cos();
                let (dx, dy) = (x - from_x, y - from_y);
                let (across, down) = (dx * cos + dy * sin, dy * cos - dx * sin);
                stands_in(across, label.width, place.width) && stands_in(down, label.height, place.height)
            }
            Form::Outline(outline) => outline.route.and_then(|at| outline.parts.get(at)).is_some_and(|route| self.is_an_arrow(owner, route)),
            Form::Nothing | Form::Picture => false,
        }
    }
}

/// Whether a text of the length `text`, whose middle is `off` from the middle of its box of the length `held`, stands in the box: its middle is in it, or it is too long for the box and runs
/// over an edge from the place it has there.
fn stands_in(off: f64, text: f64, held: f64) -> bool {
    /// What the source editor leaves free at each side of a text, px.
    const FREE: f64 = 5.0;
    off.abs() <= if text > held - 2.0 * FREE { text.max(held) / 2.0 + FREE + 1e-6 } else { held / 2.0 }
}

/// The `ID` of the one other shape that the formulas of both pins of `shape` name.
fn followed(node: &Node, shape: &Shape) -> Option<u32> {
    if !node.left_out.is_empty() {
        return None;
    }
    let named = |name: &str| -> Option<u32> {
        let formula = shape.sheet.cell(name)?.formula.text()?;
        if formula.len() > MAX_FORMULA || !formula.contains("Sheet.") {
            return None;
        }
        let mut ids = sheet_refs(formula).into_iter().map(|(_, _, id)| id);
        let first = ids.next()?;
        ids.all(|id| id == first).then_some(first)
    };
    named("PinX").filter(|owner| named("PinY") == Some(*owner) && *owner != shape.id)
}
