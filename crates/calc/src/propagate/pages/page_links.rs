//! The sheets that name a page, for every page of a document and the sheets no page holds, kept from one edit to the next: see `docs/recalculation.md`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Page, Sheet, SheetRef};

use crate::eval::Evaluator;
use crate::propagate::affected::{Found, MasterCross, Reader, classify_sheet, page_of};
use crate::propagate::changes::{SectionFormulas, each_formula};
use crate::rules;

use super::{Designator, Entry, Gathered, LinkGlobal, LinkPage, MasterShapes, Named, PageNames, Target, Unpaged, Update, scan_formula, style_given};

/// The sheets that name a page, for every page of a document and the sheets no page holds, kept from one edit to the next: see `docs/recalculation.md`.
#[derive(Debug, Default)]
pub(crate) struct PageLinks {
    pages: HashMap<u32, LinkPage>,
    global: LinkGlobal,
    /// The sheets that name each page name, in the order of the pages and a walk of each, then the sheets no page holds; rebuilt when a list changed.
    by_name: HashMap<Designator, Vec<SheetRef>>,
    /// The sheets that read at run time, which are read as naming every page.
    wild: Vec<SheetRef>,
    /// The sheets that read the list of pages.
    listy: Vec<SheetRef>,
    /// The sheets that name the document's sheet, a style's and a master's, in the order of the document.
    of_doc: Vec<SheetRef>,
    of_styles: Vec<SheetRef>,
    pub(super) of_masters: Vec<SheetRef>,
    /// What the listing is charged, as accounted: every page's entries and the sheets no page holds.
    pub(crate) bytes: u64,
}

impl PageLinks {
    /// Lets the listing go.
    pub(crate) fn clear(&mut self) {
        *self = PageLinks::default();
    }

    /// Brings the listing to the state of `doc` and charges it to the commit's memory. A document of one page has none for its pages (no other page reads them), unless `every_page` says a
    /// change to the pages is being worked out, and a budget that runs out leaves none.
    pub(crate) fn sync(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document, every_page: bool) {
        if !ev.ctx.hold_bytes(self.bytes) {
            self.clear();
            return;
        }
        let Some(mut changed) = self.global.sync(ev, doc) else {
            self.clear();
            return;
        };
        if doc.pages.len() < 2 && !every_page {
            changed |= !self.pages.is_empty();
            self.pages.clear();
        } else {
            let mut seen: HashSet<u32> = HashSet::with_capacity(doc.pages.len());
            let (masters, epoch) = (&self.global.master_shapes, self.global.epoch);
            for page in doc.pages.iter() {
                // A page whose `ID` an earlier page has is not addressable: a reference reaches the first.
                if !seen.insert(page.id) || self.pages.get(&page.id).is_some_and(|old| Arc::ptr_eq(&old.page, page) && old.epoch == epoch) {
                    continue;
                }
                let kept = self.pages.remove(&page.id);
                let Some((entry, differs)) = refresh(ev, doc, page, kept, masters, epoch) else {
                    self.clear();
                    return;
                };
                changed |= differs;
                self.pages.insert(page.id, entry);
            }
            let before = self.pages.len();
            self.pages.retain(|id, gone| {
                let keep = seen.contains(id);
                if !keep {
                    ev.ctx.release_bytes(gone.bytes);
                }
                keep
            });
            changed |= self.pages.len() != before;
        }
        self.bytes = self.pages.values().map(|p| p.bytes).fold(self.global.bytes, u64::saturating_add);
        if changed {
            self.rebuild(doc);
        }
    }

    /// Lists the sheets that name each page name, page by page in the order of the document, and then the sheets no page holds. **Each place pushed here is one name of one entry**, which the
    /// entry's bytes were charged for when it was made ([`Named::bytes`]: a place and a quarter of one for each name), within the commit's memory and before this runs: a listing that passed
    /// the memory was given up by [`PageLinks::sync`] and is not built, and one that is kept is charged again by each commit that uses it.
    fn rebuild(&mut self, doc: &Document) {
        let mut by_name: HashMap<Designator, Vec<SheetRef>> = HashMap::new();
        let (mut wild, mut listy): (Vec<SheetRef>, Vec<SheetRef>) = (Vec::new(), Vec::new());
        let (mut of_doc, mut of_styles, mut of_masters): (Vec<SheetRef>, Vec<SheetRef>, Vec<SheetRef>) = (Vec::new(), Vec::new(), Vec::new());
        let mut list = |entry: &Entry| {
            for one in entry.named.names.iter() {
                by_name.entry(one.clone()).or_default().push(entry.sheet.clone());
            }
            if entry.named.wild {
                wild.push(entry.sheet.clone());
            }
            if entry.named.list.any() {
                listy.push(entry.sheet.clone());
            }
            if entry.named.unpaged.doc {
                of_doc.push(entry.sheet.clone());
            }
            if entry.named.unpaged.styles {
                of_styles.push(entry.sheet.clone());
            }
            if entry.named.unpaged.masters {
                of_masters.push(entry.sheet.clone());
            }
        };
        for page in doc.pages.iter() {
            let Some(entry) = self.pages.get(&page.id) else { continue };
            if !Arc::ptr_eq(&entry.page, page) {
                continue;
            }
            entry.sheets.iter().for_each(&mut list);
        }
        self.global.each_entry(doc, &mut list);
        self.by_name = by_name;
        self.wild = wild;
        self.listy = listy;
        self.of_doc = of_doc;
        self.of_styles = of_styles;
        self.of_masters = of_masters;
    }

    /// The sheets that name `page` and are not on it, each once, in the order of the document: the ones whose formulas may read a cell of it.
    pub(crate) fn naming(&self, page: &Page) -> Vec<SheetRef> {
        let mut out: Vec<SheetRef> = Vec::new();
        let mut known: HashSet<&SheetRef> = HashSet::new();
        for one in Designator::naming(page) {
            for sheet in self.by_name.get(&one).into_iter().flatten() {
                if page_of(sheet) != Some(page.id) && known.insert(sheet) {
                    out.push(sheet.clone());
                }
            }
        }
        out
    }

    /// The sheets that name the sheets `target` is (`TheDoc!`, `Styles!`, `Masters[..]!`) and are not on page `except`, each once, in the order of the document: the ones whose formulas may read a cell of
    /// them. The sheets of the page the commit is for are left out: its own graph answers them. A target that is a page has none here (`naming` says them).
    pub(crate) fn naming_unpaged(&self, target: Target, except: u32) -> Vec<SheetRef> {
        let all = match target {
            Target::Page(_) => return Vec::new(),
            Target::Doc => &self.of_doc,
            Target::Styles => &self.of_styles,
            Target::Masters => &self.of_masters,
        };
        // A page whose `ID` an earlier page has is listed once for each (`rebuild`): each sheet is given once.
        let mut known: HashSet<&SheetRef> = HashSet::new();
        all.iter().filter(|sheet| page_of(sheet) != Some(except) && known.insert(sheet)).cloned().collect()
    }

    /// Whether a sheet no page holds names the sheets `target` is, or reads at run time (which reads any sheet).
    pub(crate) fn named_off_pages(&self, target: Target) -> bool {
        let named = match target {
            Target::Page(_) => return false,
            Target::Doc => &self.of_doc,
            Target::Styles => &self.of_styles,
            Target::Masters => &self.of_masters,
        };
        named.iter().chain(&self.wild).any(|sheet| page_of(sheet).is_none())
    }

    /// The cells that read at run time (`EVALTEXT`, `EVALCELL`, and what else a sheet that holds one reads without naming it) in the sheets that read every page, in the order of the
    /// document: worked out once after a change to a cell of any page. A step for each cell of those sheets, as a classification of the sheets of a page costs.
    pub(crate) fn wild_readers(&self, ev: &mut Evaluator<'_, '_>, formulas: &mut SectionFormulas) -> Vec<Reader> {
        let mut gathered = Gathered::default();
        let mut memo = MasterCross::default();
        'sheets: for sheet in &self.wild {
            let Some(data) = ev.res.sheet(sheet) else { continue };
            let mut found = Found::default();
            classify_sheet(ev, sheet, data, &mut memo, formulas, &mut found);
            for (reader, _) in found.dynamic {
                if !gathered.add(ev, reader) {
                    break 'sheets;
                }
            }
        }
        gathered.out
    }

    /// The cells whose formulas name a page in `names`, read at run time, or (when `names` says the list of pages changed) read that list: the cells to work out after a change to the
    /// pages themselves, in the order of the document. A cell an instance inherits from a master shape is the instance's.
    pub(crate) fn readers_naming(&self, ev: &mut Evaluator<'_, '_>, names: &PageNames) -> Vec<Reader> {
        let wanted: HashSet<&Designator> = names.names.iter().collect();
        let mut sheets: Vec<&SheetRef> = Vec::new();
        let mut known: HashSet<&SheetRef> = HashSet::new();
        for one in &names.names {
            for sheet in self.by_name.get(one).into_iter().flatten() {
                if known.insert(sheet) {
                    sheets.push(sheet);
                }
            }
        }
        for sheet in self.wild.iter().chain(names.list.any().then_some(&self.listy).into_iter().flatten()) {
            if known.insert(sheet) {
                sheets.push(sheet);
            }
        }
        let matches = |read: &Named| read.wild || read.list.is_changed_by(names.list) || read.names.iter().any(|d| wanted.contains(d));
        let mut formulas = SectionFormulas::default();
        let mut shapes: HashMap<SheetRef, Arc<Vec<(CellAddr, Named)>>> = HashMap::new();
        // **Everything found is charged** to the commit, a step for each sheet and for each cell of a master shape looked at for an instance, and the memory of each cell kept; each cell is found
        // once, by a set made as the cells are met. The walk ends the moment the budget or the memory runs out.
        let mut gathered = Gathered::default();
        'sheets: for sheet in sheets {
            if !ev.steps(1) {
                break;
            }
            let Some(data) = ev.res.sheet(sheet) else { continue };
            for (addr, read) in scan_cells(ev, sheet, data, &mut formulas) {
                if matches(&read) && !gathered.add(ev, (sheet.clone(), addr)) {
                    break 'sheets;
                }
            }
            // An instance inherits the formulas of its master shape, which are its own cells to work out as far as they name what changed.
            let SheetRef::Shape(at) = sheet else { continue };
            if self.global.master_shapes.is_empty() || !ev.steps(1) {
                continue;
            }
            let Ok(Some(step)) = ev.res.master_step(at) else { continue };
            let master = SheetRef::Shape(step.shape);
            if self.global.master_shapes.get(&master).is_none() {
                continue;
            }
            let cells = match shapes.get(&master) {
                Some(known) => Arc::clone(known),
                None => {
                    let found = ev.res.sheet(&master).map(|data| scan_cells(ev, &master, data, &mut formulas)).unwrap_or_default();
                    let found = Arc::new(found);
                    shapes.insert(master, Arc::clone(&found));
                    found
                }
            };
            // A step for each cell of the master shape looked at, before it is.
            if !ev.steps(cells.len()) {
                break;
            }
            for (addr, _) in cells.iter().filter(|(_, read)| matches(read)) {
                if !gathered.add(ev, (sheet.clone(), addr.clone())) {
                    break 'sheets;
                }
            }
        }
        gathered.out
    }
}

/// The cells of a sheet whose formulas (held, or given by a style) read something the listing looks for, each with what it reads: found by the walk of [`scan_sheet`](super::scan_sheet), for the readers of a change to the pages.
fn scan_cells(ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, data: &Sheet, memo: &mut SectionFormulas) -> Vec<(CellAddr, Named)> {
    // What a change to the pages gave another reading is a name a page is found by, a call that reads at run time or the list of pages: the sheets no page holds are not looked for.
    let look = Unpaged::default();
    let mut out: Vec<(CellAddr, Named)> = Vec::new();
    let mut text_bytes = 0_usize;
    each_formula(data, memo, |addr, formula| {
        let Some(formula) = formula else { return };
        text_bytes = text_bytes.saturating_add(formula.source.len());
        let one = scan_formula(ev, formula, look);
        if !one.is_empty() {
            out.push((addr.clone(), one));
        }
    });
    for (addr, formula) in style_given(ev, sheet, data, memo) {
        text_bytes = text_bytes.saturating_add(formula.source.len());
        let one = scan_formula(ev, &formula, look);
        if !one.is_empty() {
            out.push((addr, one));
        }
    }
    let _ = ev.steps(text_bytes.div_ceil(rules::UNITS_PER_STEP));
    out
}

/// The listing of `page` put right from the one `kept` (made for another allocation of it), or made whole: with whether the sheets that name a page are others than before. `None` when the
/// budget ran out. A listing made under another listing of the master shapes is made again.
fn refresh(
    ev: &mut Evaluator<'_, '_>,
    doc: &Document,
    page: &Arc<Page>,
    kept: Option<LinkPage>,
    masters: &MasterShapes,
    epoch: u64,
) -> Option<(LinkPage, bool)> {
    let Some(mut old) = kept else { return LinkPage::make(ev, doc, page, masters, epoch).map(|made| (made, true)) };
    if old.epoch != epoch {
        ev.ctx.release_bytes(old.bytes);
        return LinkPage::make(ev, doc, page, masters, epoch).map(|made| (made, true));
    }
    match old.bring_up_to_date(ev, page, masters) {
        Update::Same => Some((old, false)),
        Update::Changed => Some((old, true)),
        Update::Remake => {
            ev.ctx.release_bytes(old.bytes);
            if ev.ctx.stats.budget_exhausted { None } else { LinkPage::make(ev, doc, page, masters, epoch).map(|made| (made, true)) }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/propagate/pages/page_links/tests.rs"]
mod tests;
