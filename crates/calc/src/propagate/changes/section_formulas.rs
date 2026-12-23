//! The cells of the sections of a page that hold a formula or inherit one, **listed once for a section however many sheets hold it**: the copies of a shape share their sections (a paste, a duplicate, a file's thousand copies of one connector), and the walks of a commit (the page's index, the cells of a sheet that read its own cells) walked every cell of a shared section of thousands of rows of constants for each copy: ten thousand connectors sharing a route of 4,000 rows were hundreds of millions of cells for a move that changed only their ends.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Formula, FormulaSlot, Section};

use super::each_section_cell;

/// The most cells [`SectionFormulas`] keeps for one commit, over all the sections it has listed: past it a section is walked each time it is asked for, as before.
const MAX_LISTED_FORMULAS: usize = 1 << 18;

/// The cells of the sections of a page that hold a formula or inherit one, **listed once for a section however many sheets hold it**: the copies of a
/// shape share their sections (a paste, a duplicate, a file's thousand copies of one connector), and without the list the walks of a commit (the
/// page's index, the cells of a sheet that read its own cells) walk every cell of a shared section of thousands of rows of constants for each copy:
/// ten thousand connectors sharing a route of 4,000 rows are hundreds of millions of cells for a move that changes only their ends. A section is
/// known by its pointer, and the list holds the section, so that the pointer is never another's while the list is kept; a list is made by a walk of
/// the section's cells, and is what that walk would hand out, in its order.
#[derive(Default)]
pub(crate) struct SectionFormulas {
    by: HashMap<usize, (Arc<Section>, std::rc::Rc<[FormulaCell]>)>,
    kept: usize,
}

/// A cell of a section that a walk of formulas looks at: its address, and its formula for a cell that holds one (`Local`), none for one that inherits it (`Inh`).
type FormulaCell = (CellAddr, Option<Arc<Formula>>);

impl SectionFormulas {
    /// The cells of `section` that hold a formula or inherit one, in the order [`each_section_cell`] meets them.
    pub(super) fn of(&mut self, section: &Arc<Section>) -> std::rc::Rc<[FormulaCell]> {
        let key = Arc::as_ptr(section) as usize;
        if let Some((_, list)) = self.by.get(&key) {
            return std::rc::Rc::clone(list);
        }
        let mut list: Vec<FormulaCell> = Vec::new();
        each_section_cell(section, |addr, cell| match &cell.formula {
            FormulaSlot::Local(formula) => list.push((addr, Some(Arc::clone(formula)))),
            FormulaSlot::Inherit => list.push((addr, None)),
            _ => {}
        });
        let list: std::rc::Rc<[FormulaCell]> = list.into();
        if self.kept.saturating_add(list.len()) <= MAX_LISTED_FORMULAS {
            self.kept = self.kept.saturating_add(list.len());
            self.by.insert(key, (Arc::clone(section), std::rc::Rc::clone(&list)));
        }
        list
    }
}
