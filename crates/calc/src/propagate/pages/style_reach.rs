//! **The formulas a sheet inherits from a style** (the ones it inherits from a master shape are): a cell the sheet holds as `Inh` whose formula the chain finds on a style is that formula, worked out on the sheet.

use std::collections::{HashMap, HashSet, VecDeque};

use diacraft_doc::{Links, Sheet, SheetRef};

use crate::eval::Evaluator;
use crate::propagate::affected::reaches_beyond_own_sheet;
use crate::propagate::changes::{SectionFormulas, each_formula};
use crate::rules::{self, KEY_BYTES};

use super::{Unpaged, scan_formula};

/// **The formulas a sheet inherits from a style** (the ones it inherits from a master shape are): a cell the sheet holds as `Inh` whose formula the chain finds on a style is that formula,
/// worked out on the sheet. The styles that hold a formula the listing or the graph looks at (one that names a page, the document's sheet, the styles or the masters, reads at run time or reads the
/// list of pages, or reads beyond its sheet), and the styles based on one, are what a sheet's links are looked at against: **a sheet no link of which names such a style is not asked for its
/// inherited cells at all**, so a drawing whose styles hold no such formula costs nothing here.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct StyleReach {
    ids: HashSet<u32>,
}

impl StyleReach {
    /// The styles of the evaluator's document that hold a formula looked at, and those based on one (by any of their three links, which name the styles they are based on). A step for each
    /// style and for each one reached, its place in the set held memory.
    pub(super) fn of(ev: &mut Evaluator<'_, '_>) -> StyleReach {
        let doc = ev.doc;
        let mut seen: HashSet<u32> = HashSet::new();
        let mut based_on: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut direct: Vec<u32> = Vec::new();
        for style in doc.styles.iter() {
            // A style whose `ID` an earlier style has is not addressable.
            if !seen.insert(style.id) {
                continue;
            }
            if !ev.steps(1) || !ev.ctx.hold_bytes(KEY_BYTES) {
                break;
            }
            let links = style.sheet.links;
            for parent in [links.line, links.fill, links.text].into_iter().flatten() {
                based_on.entry(parent).or_default().push(style.id);
            }
            if holds_a_formula_looked_at(ev, &style.sheet) {
                direct.push(style.id);
            }
        }
        let mut ids: HashSet<u32> = HashSet::new();
        let mut queue: VecDeque<u32> = VecDeque::new();
        for id in direct {
            if ids.insert(id) {
                queue.push_back(id);
            }
        }
        while let Some(id) = queue.pop_front() {
            if !ev.steps(1) {
                break;
            }
            for child in based_on.get(&id).into_iter().flatten() {
                if ids.insert(*child) {
                    queue.push_back(*child);
                }
            }
        }
        StyleReach { ids }
    }

    /// Whether no style gives a formula that is looked at.
    pub(crate) fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// Whether `sheet` (whose cells are `data`) can be given a formula by such a style: one of its links names one, or, for a shape that is an instance, one of its master shape's links does (a shape
    /// with no link of a family has its master shape's), or the root style does (the cells with no family are read from it).
    pub(crate) fn gives(&self, ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, data: &Sheet) -> bool {
        if self.ids.is_empty() {
            return false;
        }
        let named = |links: &Links| [links.line, links.fill, links.text].into_iter().flatten().any(|id| self.ids.contains(&id));
        if self.ids.contains(&0) || named(&data.links) {
            return true;
        }
        let SheetRef::Shape(at) = sheet else { return false };
        if !ev.steps(1) {
            return false;
        }
        let Ok(Some(step)) = ev.res.master_step(at) else { return false };
        ev.res.sheet(&SheetRef::Shape(step.shape)).is_some_and(|master| named(&master.links))
    }
}

/// Whether a sheet holds a formula that the listing or the classification looks at: charged by the text of each formula and its nodes, and left as soon as one is found.
fn holds_a_formula_looked_at(ev: &mut Evaluator<'_, '_>, sheet: &Sheet) -> bool {
    let mut found = false;
    let mut text_bytes = 0_usize;
    each_formula(sheet, &mut SectionFormulas::default(), |_, formula| {
        let Some(formula) = formula else { return };
        text_bytes = text_bytes.saturating_add(formula.source.len());
        if found || ev.ctx.stats.budget_exhausted {
            return;
        }
        found = !scan_formula(ev, formula, Unpaged::ALL).is_empty() || reaches_beyond_own_sheet(ev, formula);
    });
    let _ = ev.steps(text_bytes.div_ceil(rules::UNITS_PER_STEP));
    found
}
