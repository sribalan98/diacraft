//! The rows one shape's outline merges. A section costs its rows to merge (the sheet's, its master's and the styles') whether or not the outline
//! walks them, so what a shape may merge is bounded beside what it may walk.

use diacraft_engine::doc::{EffectiveRow, Resolver, SectionKey, SheetRef};

/// The rows merged for one shape after which no further section is read: what eight sections of full length hold.
const MOST: usize = 8 * super::MAX_ROWS;

/// The rows merged so far for the outline of one shape.
#[derive(Default)]
pub(super) struct Merged(usize);

impl Merged {
    /// The rows of the section `key`; `None` when the outline has merged its share already, or has walked every point it may (`budget` 0).
    pub(super) fn rows<'a>(&mut self, res: &Resolver<'a>, sheet: &SheetRef, key: &SectionKey, budget: usize) -> Option<Vec<EffectiveRow<'a>>> {
        if budget == 0 || self.0 >= MOST {
            return None;
        }
        self.0 = self.0.saturating_add(res.rows_held(sheet, key)?);
        res.effective_rows(sheet, key)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/scene/merged/tests.rs"]
mod tests;
