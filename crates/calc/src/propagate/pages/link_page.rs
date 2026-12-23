//! What one page holds of the listing: the page it was made for (held, so that a pointer to it is none other's), and its sheets that name a page, in the order of a walk.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Owner, Page, Sheet, SheetRef};

use crate::eval::Evaluator;
use crate::propagate::changes::SectionFormulas;
use crate::propagate::index::{Replaced, replaced_in, same_formulas};
use crate::recalc::walk_page;

use super::{Entry, MasterShapes, Update, entry_of};

/// What one page holds of the listing: the page it was made for (held, so that a pointer to it is none other's), and its sheets that name a page, in the order of a walk.
#[derive(Debug)]
pub(super) struct LinkPage {
    pub(super) page: Arc<Page>,
    pub(super) sheets: Vec<Entry>,
    /// What the entries are charged, as accounted.
    pub(super) bytes: u64,
    /// The listing of the master shapes the instances were looked at under ([`LinkGlobal::epoch`](super::link_global::LinkGlobal::epoch)).
    pub(super) epoch: u64,
}

impl LinkPage {
    /// The listing of `page`, made by a walk of its sheets. `None` when the budget ran out on the way.
    pub(super) fn make(ev: &mut Evaluator<'_, '_>, doc: &Document, page: &Arc<Page>, masters: &MasterShapes, epoch: u64) -> Option<LinkPage> {
        let mut found = LinkPage { page: Arc::clone(page), sheets: Vec::new(), bytes: 0, epoch };
        let mut memo = SectionFormulas::default();
        let mut over = false;
        walk_page(doc, page.id, &mut |sheet, data| {
            if over {
                return;
            }
            if let Some(entry) = entry_of(ev, sheet, data, &mut memo, masters) {
                if !ev.ctx.hold_bytes(entry.bytes) {
                    over = true;
                    return;
                }
                found.bytes = found.bytes.saturating_add(entry.bytes);
                found.sheets.push(entry);
            }
        });
        (!over && !ev.ctx.stats.budget_exhausted).then_some(found)
    }

    /// Puts the listing right for `page`, which is another allocation than the one it was made for: only the sheets the edits since replaced are looked at again. [`Update::Remake`]
    /// when it is to be made again whole (the shapes are not the same shapes in the same places) or the budget ran out.
    pub(super) fn bring_up_to_date(&mut self, ev: &mut Evaluator<'_, '_>, page: &Arc<Page>, masters: &MasterShapes) -> Update {
        let owner = Owner::Page(page.id);
        let mut replaced: Vec<Replaced> = Vec::new();
        if !Arc::ptr_eq(&self.page.sheet, &page.sheet) {
            replaced.push(Replaced { sheet: SheetRef::Page(page.id), was: Arc::clone(&self.page.sheet), now: Arc::clone(&page.sheet) });
        }
        if !replaced_in(&self.page.shapes, &page.shapes, owner, &mut Vec::new(), &mut replaced, ev) {
            return Update::Remake;
        }
        let mut again: Vec<(SheetRef, Arc<Sheet>)> = Vec::new();
        for r in &replaced {
            match same_formulas(ev, &r.was, &r.now) {
                Some(true) => {}
                Some(false) => again.push((r.sheet.clone(), Arc::clone(&r.now))),
                None => return Update::Remake,
            }
        }
        let changed = !again.is_empty();
        if changed {
            let gone: HashSet<&SheetRef> = again.iter().map(|(sheet, _)| sheet).collect();
            if !ev.work(self.sheets.len().saturating_mul(8)) {
                return Update::Remake;
            }
            let mut released = 0_u64;
            self.sheets.retain(|entry| {
                let drop = gone.contains(&entry.sheet);
                if drop {
                    released = released.saturating_add(entry.bytes);
                }
                !drop
            });
            ev.ctx.release_bytes(released);
            self.bytes = self.bytes.saturating_sub(released);
            let mut memo = SectionFormulas::default();
            for (sheet, data) in again {
                let Some(entry) = entry_of(ev, &sheet, &data, &mut memo, masters) else { continue };
                if !ev.ctx.hold_bytes(entry.bytes) {
                    return Update::Remake;
                }
                self.bytes = self.bytes.saturating_add(entry.bytes);
                self.sheets.push(entry);
            }
            self.sheets.sort_by(|a, b| walk_order(&a.sheet).cmp(&walk_order(&b.sheet)));
        }
        self.page = Arc::clone(page);
        if ev.ctx.stats.budget_exhausted {
            Update::Remake
        } else if changed {
            Update::Changed
        } else {
            Update::Same
        }
    }
}

/// Where a sheet is in a walk of its page: the page's own sheet, then the shapes by their places.
fn walk_order(sheet: &SheetRef) -> (u8, &[u32]) {
    match sheet {
        SheetRef::Page(_) => (0, &[]),
        SheetRef::Shape(at) => (1, at.path.as_slice()),
        _ => (2, &[]),
    }
}
