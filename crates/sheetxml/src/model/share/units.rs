//! Equal sheets and sections of shapes that are made, and not read, are one allocation: what a decode does with the units of a file ([`super`]), done for an import that makes shapes.
//!
//! A thousand instances of one master of one size hold the geometry of its members a thousand times, and all of it is equal. The model takes one allocation in as many places as there are, as
//! the open of a `.diacraft` file makes it, and an edit of one of the shapes copies what it writes. A unit is found by the key the encoder finds it by, and **no key is the proof**: each is
//! compared in full by the model's own `==`, and has to have its cells in the same order, which `==` does not look at. A key holds at most [`BUCKET_MAX`] units.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Section, Shape, ShapeList, Sheet};

use super::BUCKET_MAX;
use crate::model::byvalue::{equal_sheets, section_key, sheet_key};

/// The sheets and sections met so far, each different one once.
///
/// It holds them, so a write to a shape copies them while it is there: let it go before the shapes are edited.
#[derive(Debug, Default)]
pub struct SharedUnits {
    sections: HashMap<u64, Vec<Arc<Section>>>,
    sheets: HashMap<u64, Vec<Arc<Sheet>>>,
    /// The addresses of the units held here: no other unit has one of them as long as they are held.
    held: HashSet<usize>,
}

impl SharedUnits {
    /// Gives `shape` and its members the sheets and sections met before in the place of equal ones of their own. What the shape says is the same.
    pub fn share(&mut self, shape: &mut Arc<Shape>) {
        if let Some(shared) = self.shared(shape, 1) {
            *shape = shared;
        }
    }

    /// `shape`, at `depth` from the top, with the units held here. `None` when it has no other.
    fn shared(&mut self, shape: &Arc<Shape>, depth: usize) -> Option<Arc<Shape>> {
        let sheet = self.sheet(&shape.sheet);
        let mut children: Option<ShapeList> = None;
        // No drawing holds a shape deeper than this, so the recursion ends here.
        if depth < MAX_SHAPE_DEPTH {
            for (at, member) in shape.children.iter().enumerate() {
                if let Some(shared) = self.shared(member, depth + 1)
                    && let Some(place) = children.get_or_insert_with(|| shape.children.clone()).get_mut(at)
                {
                    *place = shared;
                }
            }
        }
        if sheet.is_none() && children.is_none() {
            return None;
        }
        let own = Shape::clone(shape);
        Some(Arc::new(Shape {
            sheet: sheet.unwrap_or_else(|| Arc::clone(&shape.sheet)),
            children: children.unwrap_or_else(|| shape.children.clone()),
            ..own
        }))
    }

    /// The sheet to hold in the place of `sheet`: an equal one met before, or itself with the sections met before. `None` when that is `sheet` as it is.
    fn sheet(&mut self, sheet: &Arc<Sheet>) -> Option<Arc<Sheet>> {
        if self.held.contains(&address(sheet)) {
            return None;
        }
        let sections: Vec<Option<Arc<Section>>> = sheet.sections.iter().map(|section| self.section(section)).collect();
        let is_changed = sections.iter().any(Option::is_some);
        let mut own = Arc::clone(sheet);
        if is_changed {
            for (place, shared) in Arc::make_mut(&mut own).sections.iter_mut().zip(sections) {
                if let Some(shared) = shared {
                    *place = shared;
                }
            }
        }
        // Equal sections are one allocation by now, but for those a full key has no room for: their sheets are then not found equal, which costs only their room.
        let classes = addresses(&own);
        let alike = self.sheets.entry(sheet_key(&own, &classes)).or_default();
        if let Some(same) = alike.iter().find(|other| equal_sheets(other, &addresses(other), &own, &classes)) {
            return Some(Arc::clone(same));
        }
        if alike.len() < BUCKET_MAX {
            self.held.insert(address(&own));
            alike.push(Arc::clone(&own));
        }
        is_changed.then_some(own)
    }

    /// The section met before that is equal to `section`. `None` when there is none, and when it is `section` itself.
    fn section(&mut self, section: &Arc<Section>) -> Option<Arc<Section>> {
        if self.held.contains(&address(section)) {
            return None;
        }
        let alike = self.sections.entry(section_key(section)).or_default();
        if let Some(same) = alike.iter().find(|other| *other == section && other.same_cell_order(section)) {
            return Some(Arc::clone(same));
        }
        if alike.len() < BUCKET_MAX {
            self.held.insert(address(section));
            alike.push(Arc::clone(section));
        }
        None
    }
}

fn address<T>(unit: &Arc<T>) -> usize {
    Arc::as_ptr(unit).addr()
}

/// The addresses of the sections of `sheet`, which tell them apart once equal ones are one.
fn addresses(sheet: &Sheet) -> Vec<usize> {
    sheet.sections.iter().map(address).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/share/units/tests.rs"]
mod tests;
