//! The sheets no page holds, in the listing: the document's sheet, each style's, each master's page sheet and its shapes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Master, Sheet, SheetRef, Style};

use crate::eval::Evaluator;
use crate::propagate::affected::reaches_beyond_own_sheet;
use crate::propagate::changes::{SectionFormulas, each_formula};
use crate::recalc::walk_master;
use crate::rules;

use super::{Entry, MasterShapes, Named, Part, Unpaged, entry_of};

/// The sheets no page holds, in the listing: the document's sheet, each style's, each master's page sheet and its shapes. See `docs/recalculation.md`, "The page links".
#[derive(Debug, Default)]
pub(super) struct LinkGlobal {
    sheet: Option<Part<Sheet>>,
    pub(super) styles: HashMap<u32, Part<Style>>,
    pub(super) masters: HashMap<u32, Part<Master>>,
    /// The master shapes that name something, for the instances that inherit from them, and which sheets no page holds a chain can change ([`Inherits`](super::inherits::Inherits)).
    pub(super) master_shapes: MasterShapes,
    /// Whether the document's sheet holds a formula that reads beyond its own sheet.
    doc_reads: bool,
    /// Whether some style held a formula the listing looks at ([`StyleReach`](super::style_reach::StyleReach)) when the styles were last put right.
    styled: bool,
    /// Moves when [`LinkGlobal::master_shapes`] changes, or a style changes while a style gives a sheet a formula the listing looks at, so that the listing of a page made under another is made again.
    pub(super) epoch: u64,
    /// What the entries are charged, as accounted.
    pub(super) bytes: u64,
}

impl LinkGlobal {
    /// Brings the listing of the sheets no page holds to the state of `doc`, looking again only at what an edit replaced (by pointer). → whether anything is listed otherwise than it was;
    /// `None` when the budget ran out.
    pub(super) fn sync(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document) -> Option<bool> {
        let mut changed = self.sync_document(ev, doc)?;
        let mut seen: HashSet<u32> = HashSet::new();
        let (styles_changed, styles_replaced) = self.sync_styles(ev, doc, &mut seen)?;
        changed |= styles_changed;
        self.sync_style_reach(ev, styles_replaced);
        changed |= self.sync_masters(ev, doc, &mut seen)?;
        self.bytes = self
            .sheet
            .iter()
            .map(|p| p.bytes)
            .chain(self.styles.values().map(|p| p.bytes))
            .chain(self.masters.values().map(|p| p.bytes))
            .fold(0, u64::saturating_add);
        Some(changed)
    }

    /// The document's own sheet, listed when an edit replaced it.
    fn sync_document(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document) -> Option<bool> {
        if self.sheet.as_ref().is_some_and(|held| Arc::ptr_eq(&held.part, &doc.sheet)) {
            return Some(false);
        }
        let none = MasterShapes::default();
        if let Some(old) = self.sheet.take() {
            ev.ctx.release_bytes(old.bytes);
        }
        let mut part = Part::new(&doc.sheet);
        let entry = entry_of(ev, &SheetRef::Document, &doc.sheet, &mut SectionFormulas::default(), &none);
        if !part.add(ev, entry) || ev.ctx.stats.budget_exhausted {
            return None;
        }
        self.doc_reads = holds_a_formula_that_reads_beyond(ev, &doc.sheet);
        self.sheet = Some(part);
        Some(true)
    }

    /// Each style's sheet, keyed by its `ID`, dropping styles the document no longer holds. → whether the listing changed, and whether a style was put in or taken out.
    fn sync_styles(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document, seen: &mut HashSet<u32>) -> Option<(bool, bool)> {
        let mut changed = false;
        let mut styles_replaced = false;
        let none = MasterShapes::default();
        for style in doc.styles.iter() {
            // A style whose `ID` an earlier style has is not addressable.
            if !seen.insert(style.id) || self.styles.get(&style.id).is_some_and(|held| Arc::ptr_eq(&held.part, style)) {
                continue;
            }
            if let Some(old) = self.styles.remove(&style.id) {
                ev.ctx.release_bytes(old.bytes);
            }
            let mut part = Part::new(style);
            let entry = entry_of(ev, &SheetRef::Style(style.id), &style.sheet, &mut SectionFormulas::default(), &none);
            if !part.add(ev, entry) || ev.ctx.stats.budget_exhausted {
                return None;
            }
            self.styles.insert(style.id, part);
            changed = true;
            styles_replaced = true;
        }
        let before = self.styles.len();
        self.styles.retain(|id, gone| {
            let keep = seen.contains(id);
            if !keep {
                ev.ctx.release_bytes(gone.bytes);
            }
            keep
        });
        styles_replaced |= self.styles.len() != before;
        changed |= self.styles.len() != before;
        Some((changed, styles_replaced))
    }

    /// **A formula a shape inherits from a style**: the listing of a page holds, for a shape, what the formulas it gets from a style name, which an edit of a style (or of what it is based on)
    /// changes without the page's own sheets changing. A page's listing made under the styles as they were is made again, when a style gave a sheet a formula that is looked at before the edit
    /// or does after it (a drawing whose styles hold none has nothing to put right).
    fn sync_style_reach(&mut self, ev: &mut Evaluator<'_, '_>, styles_replaced: bool) {
        if styles_replaced {
            let now = !ev.style_reach().is_empty();
            if self.styled || now {
                self.epoch = self.epoch.saturating_add(1);
            }
            self.styled = now;
        }
    }

    /// Each master's page sheet and its shapes, and the gates and shape names that go with them.
    fn sync_masters(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document, seen: &mut HashSet<u32>) -> Option<bool> {
        // **Which sheets no page holds a chain of commits can change**: a page's listing made under other gates is made again.
        let gates = Unpaged { doc: self.doc_reads, styles: self.styled, masters: true };
        if self.master_shapes.gates != Some(gates) {
            self.master_shapes.gates = Some(gates);
            self.epoch = self.epoch.saturating_add(1);
        }
        seen.clear();
        let mut masters_changed = false;
        let none = MasterShapes::default();
        for master in doc.masters.iter() {
            if !seen.insert(master.id) || self.masters.get(&master.id).is_some_and(|held| Arc::ptr_eq(&held.part, master)) {
                continue;
            }
            if let Some(old) = self.masters.remove(&master.id) {
                ev.ctx.release_bytes(old.bytes);
            }
            let mut part = Part::new(master);
            let mut ok = true;
            let mut memo = SectionFormulas::default();
            walk_master(master, &mut |sheet, data| {
                if ok {
                    let entry = entry_of(ev, sheet, data, &mut memo, &none);
                    ok = part.add(ev, entry);
                }
            });
            if !ok || ev.ctx.stats.budget_exhausted {
                return None;
            }
            self.masters.insert(master.id, part);
            masters_changed = true;
        }
        let before = self.masters.len();
        self.masters.retain(|id, gone| {
            let keep = seen.contains(id);
            if !keep {
                ev.ctx.release_bytes(gone.bytes);
            }
            keep
        });
        masters_changed |= self.masters.len() != before;
        if masters_changed {
            let shapes: HashMap<SheetRef, Named> = self
                .masters
                .values()
                .flat_map(|part| part.sheets.iter())
                .filter(|entry| matches!(entry.sheet, SheetRef::Shape(_)))
                .map(|entry| (entry.sheet.clone(), entry.named.clone()))
                .collect();
            if shapes != self.master_shapes.shapes {
                self.master_shapes.shapes = shapes;
                self.epoch = self.epoch.saturating_add(1);
            }
        }
        Some(masters_changed)
    }

    /// The entries of the sheets no page holds, in the order of the document: its sheet, the styles, the masters.
    pub(super) fn each_entry<'a>(&'a self, doc: &'a Document, mut f: impl FnMut(&'a Entry)) {
        if let Some(part) = &self.sheet {
            part.sheets.iter().for_each(&mut f);
        }
        let mut seen: HashSet<u32> = HashSet::new();
        for style in doc.styles.iter() {
            if seen.insert(style.id)
                && let Some(part) = self.styles.get(&style.id)
            {
                part.sheets.iter().for_each(&mut f);
            }
        }
        seen.clear();
        for master in doc.masters.iter() {
            if seen.insert(master.id)
                && let Some(part) = self.masters.get(&master.id)
            {
                part.sheets.iter().for_each(&mut f);
            }
        }
    }
}

/// Whether a sheet holds a formula that reads beyond its own sheet (a qualified reference, a frame function, a call that reads at run time): charged by the text of each formula and its nodes, and
/// left as soon as one is found.
fn holds_a_formula_that_reads_beyond(ev: &mut Evaluator<'_, '_>, sheet: &Sheet) -> bool {
    let mut found = false;
    let mut text_bytes = 0_usize;
    each_formula(sheet, &mut SectionFormulas::default(), |_, formula| {
        let Some(formula) = formula else { return };
        text_bytes = text_bytes.saturating_add(formula.source.len());
        if !found && !ev.ctx.stats.budget_exhausted {
            found = reaches_beyond_own_sheet(ev, formula);
        }
    });
    let _ = ev.steps(text_bytes.div_ceil(rules::UNITS_PER_STEP));
    found
}
