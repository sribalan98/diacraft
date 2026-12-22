//! What a commit finds out as it goes and lets go of at its end.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Formula, FormulaSlot, ShapeRef, SheetRef};

use crate::eval::Evaluator;
use crate::eval::references::refs::address_of;
use crate::facts::PATH_FUNCTIONS;
use crate::propagate::changes::{SectionFormulas, each_formula};
use crate::propagate::heirs::Heirs;
use crate::propagate::pages::{CrossMap, Target};
use crate::row_numbers::numbered_form;
use crate::rules::KEY_BYTES;

use super::{KeyCell, Reader, calls_any, path_reads, place_of, written_whole};

/// What a commit finds out as it goes and lets go of at its end.
#[derive(Default)]
pub(super) struct Scratch {
    /// The readers of a cell of their own sheet, for each sheet a change has reached.
    intra: HashMap<SheetRef, Intra>,
    /// The same for the formulas a master shape holds: one for all its instances.
    master_intra: HashMap<SheetRef, Intra>,
    /// The cells of the sections those sheets hold that hold a formula or inherit one, listed once for a section however many sheets share it.
    pub(super) formulas: SectionFormulas,
    /// What the sheets that name a page, the document's sheet, the styles or the masters read of it, for each a change has reached (`None`: no sheet names it).
    pub(super) cross: HashMap<Target, Option<Rc<CrossMap>>>,
    /// The cells of the sheets that read every page, which read what their text does not name: found when first asked.
    pub(super) wild: Option<Rc<Vec<Reader>>>,
    /// The sheets that can take a cell from a style or a master's shape: walked when a cell of one first changes, with whether the walk took in the pages.
    pub(super) heirs: Option<(bool, Heirs)>,
}

/// The cells of one sheet that read a cell of the same sheet, by the cell they read.
type Intra = Rc<HashMap<KeyCell, Vec<CellAddr>>>;

impl Scratch {
    /// The cells of `sheet` that read a cell of `sheet`, by the cell read: found when first asked.
    pub(super) fn intra_of(&mut self, ev: &mut Evaluator<'_, '_>, sheet: &SheetRef) -> Intra {
        if let Some(known) = self.intra.get(sheet) {
            return Rc::clone(known);
        }
        let built: Intra = Rc::new(build_intra(ev, sheet, false, &mut self.formulas));
        self.intra.insert(sheet.clone(), Rc::clone(&built));
        built
    }

    /// The walk of the sheets that can take a cell: made when first asked, and made again, with the pages, when the pages are first wanted.
    pub(super) fn heirs(&mut self, ev: &mut Evaluator<'_, '_>, pages: bool) -> &mut Heirs {
        if pages && self.heirs.as_ref().is_some_and(|(walked, _)| !walked) {
            self.heirs = None;
        }
        &mut self.heirs.get_or_insert_with(|| (pages, Heirs::walk(ev, pages))).1
    }

    /// The same for the formulas a master shape holds itself, which every instance of it reads on itself.
    pub(super) fn master_intra_of(&mut self, ev: &mut Evaluator<'_, '_>, shape: &ShapeRef) -> Intra {
        let sheet = SheetRef::Shape(shape.clone());
        if let Some(known) = self.master_intra.get(&sheet) {
            return Rc::clone(known);
        }
        let built: Intra = Rc::new(build_intra(ev, &sheet, true, &mut self.formulas));
        self.master_intra.insert(sheet, Rc::clone(&built));
        built
    }
}

/// The cells of `sheet` whose formula names a cell of the sheet itself, by the cell named. A cell with `Inh` has the formula the chain gives
/// it; with `local_only` only the formulas the sheet holds are looked at (a master shape's, which its instances read on themselves).
fn build_intra(ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, local_only: bool, formulas: &mut SectionFormulas) -> HashMap<KeyCell, Vec<CellAddr>> {
    let mut map: HashMap<KeyCell, Vec<CellAddr>> = HashMap::new();
    let Some(data) = ev.res.sheet(sheet) else { return map };
    let mut cells: Vec<(CellAddr, Option<Arc<Formula>>)> = Vec::new();
    each_formula(data, formulas, |addr, formula| match formula {
        Some(formula) => cells.push((addr.clone(), Some(Arc::clone(formula)))),
        None if !local_only => cells.push((addr.clone(), None)),
        None => {}
    });
    for (addr, held) in cells {
        let formula = match held {
            Some(formula) => formula,
            None => {
                let from_chain = ev.res.resolve(sheet, &addr).and_then(|r| match r.formula.cell.map(|c| &c.formula) {
                    Some(FormulaSlot::Local(formula)) => Some(Arc::clone(formula)),
                    _ => None,
                });
                let Some(formula) = from_chain else { continue };
                formula
            }
        };
        if !ev.steps(1) {
            break;
        }
        let Some(facts) = ev.facts_of(&formula) else { continue };
        let reads_path = calls_any(&facts.functions, &PATH_FUNCTIONS);
        for r in facts.links().filter(|r| r.qualifiers.is_empty()) {
            // A row named by its number is any row of the section for what changes under it.
            if let Some(form) = numbered_form(&r.path) {
                if !ev.ctx.hold_bytes(KEY_BYTES) {
                    return map;
                }
                map.entry(place_of(&form.any_row())).or_default().push(addr.clone());
            }
            if let Some(named) = address_of(&r.path) {
                if !ev.ctx.hold_bytes(KEY_BYTES) {
                    return map;
                }
                map.entry(place_of(&named)).or_default().push(addr.clone());
                // A path function reads the whole section its first argument names, and the size and rounding of the shape.
                if reads_path {
                    for place in path_reads(&named) {
                        if !ev.ctx.hold_bytes(KEY_BYTES) {
                            return map;
                        }
                        map.entry(place).or_default().push(addr.clone());
                    }
                } else if let Some(place) = written_whole(&named) {
                    // A cell of a section a command writes whole is read by this formula too when the section is written (`Changes::sections`).
                    if !ev.ctx.hold_bytes(KEY_BYTES) {
                        return map;
                    }
                    map.entry(place).or_default().push(addr.clone());
                }
            }
        }
    }
    map
}
