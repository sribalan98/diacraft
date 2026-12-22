//! What the graphics after a link made.

use diacraft_doc::Document;

use crate::draw::data_graphic::definition;
use crate::draw::data_graphic::{self, Request};

use super::Give;

/// What the graphics after a link made.
#[derive(Debug, Default)]
pub(crate) struct Decorated {
    /// The highest `ID` given, 0 for none.
    pub highest: u32,
    /// The shapes given a graphic.
    pub given: Vec<u32>,
    pub notes: Vec<String>,
}

impl Decorated {
    /// Gives the shapes `ids` the graphic `give`, on a copy of the drawing that is kept when it works. → whether it did.
    pub(super) fn apply(&mut self, doc: &mut Document, page: u32, give: &Give, ids: &[u32], above: u32) -> bool {
        let mut trial = doc.clone();
        let above = above.max(self.highest);
        let made = match give {
            &Give::Design { design, ref field, range } => {
                let request = Request { design, ids, field: field.as_deref(), min: range.map(|r| r.0), max: range.map(|r| r.1), above };
                data_graphic::apply(&mut trial, page, &request).map(|a| (a.highest, a.made.iter().map(|m| m.shape).collect::<Vec<u32>>()))
            }
            Give::Definition(name) => data_graphic::apply_definition(&mut trial, page, ids, name, above).map(|g| (g.highest, g.shapes)),
            Give::OfSet(wanted) => definition::find_or_put(&mut trial, wanted)
                .and_then(|name| data_graphic::apply_definition(&mut trial, page, ids, &name, above))
                .map(|g| (g.highest, g.shapes)),
        };
        let Ok((highest, shapes)) = made else { return false };
        *doc = trial;
        self.highest = self.highest.max(highest);
        self.given.extend(shapes);
        true
    }
}
