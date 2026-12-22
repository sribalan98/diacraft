//! The shapes of the drawing, as `(page, read::shape)`, made when a link or a conflict first asks.

use std::collections::HashSet;

use diacraft_doc::Document;

/// The shapes of the drawing, as `(page, shape)`, made when a link or a conflict first asks.
#[derive(Default)]
pub(super) struct Present(Option<HashSet<(u32, u32)>>);

impl Present {
    pub(super) fn holds(&mut self, doc: &Document, at: (u32, u32)) -> bool {
        self.0
            .get_or_insert_with(|| {
                let mut out = HashSet::new();
                for page in doc.pages.iter() {
                    for (shape, _) in page.shapes.walk() {
                        out.insert((page.id, shape.id));
                    }
                }
                out
            })
            .contains(&at)
    }
}
