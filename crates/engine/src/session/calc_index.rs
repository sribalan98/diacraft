//! The readers of the cells of the open drawing's page, kept from one edit to the next (`docs/recalculation.md`, "The reader index").
//!
//! `calc` keeps in a [`ReaderIndex`] the cells that read a cell through another sheet, and puts right what an edit replaced. The index belongs to
//! **the session**, and is given to the commits its editing commands make deep in those commands, where a document is held and no session: a session
//! enters its index for the time an edit runs ([`InUse`], taken by `Session::edit_step`), and [`commit_changed`] is the one call the commands make.
//! With no session editing, an index lives for the commit.
//!
//! **Nothing depends on the index being right**: `calc` finds what an edit replaced by pointer, against the page the index was made for. **What it
//! holds is counted**: [`KeptIndex::held_bytes`] is in the session's hold on the process's ledger ([`crate::memory::Hold`]), and the index is let go
//! of when the drawing is replaced.

mod every_page;
mod in_use;
mod kept_index;

pub(crate) use every_page::EveryPage;

pub(crate) use in_use::InUse;

pub(crate) use kept_index::KeptIndex;

use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex, PoisonError};

use diacraft_calc::{Budget, Changes, CommitReport, EvalOptions, ReaderIndex, changes_between_with, commit_changed_across};
use diacraft_doc::{CellAddr, Document, SheetRef};

thread_local! {
    /// The index of the session that is editing on this thread, while it is.
    static CURRENT: RefCell<Option<Arc<Mutex<ReaderIndex>>>> = const { RefCell::new(None) };
}

thread_local! {
    /// The steps of the evaluator that the commits of the call that is making them have left, while a call shares one budget.
    static CALL_STEPS: Cell<Option<u64>> = const { Cell::new(None) };
}

thread_local! {
    /// Whether the call that is making the commits on this thread works every page of the document out whole.
    static EVERY_PAGE: Cell<bool> = const { Cell::new(false) };
}

/// For as long as it lives, the commits made on this thread draw on **one budget of steps, `total`: the budget of one call**. Each commit is given what is left and takes
/// off what it used, so the pages one call works out (the document's sheet or a style reaches every page) pass a total together and not one budget each: the budget of
/// [`Budget::DEFAULT_STEPS`] is the budget of a whole document (`diacraft_calc::rules::DEFAULT_STEPS`), and a drawing of many pages each just under it was worked out in as many budgets, which
/// a file made for it holds for hours. A commit that finds nothing left is refused as one that passed its budget is: the call is refused whole, in words. With none entered every commit has
/// the budget it asks for, as it had.
pub(crate) struct SharedSteps {
    entered: bool,
}

impl SharedSteps {
    /// One inside another leaves the outer budget in place.
    pub(crate) fn enter(total: u64) -> SharedSteps {
        let entered = CALL_STEPS.with(|left| {
            if left.get().is_some() {
                return false;
            }
            left.set(Some(total));
            true
        });
        SharedSteps { entered }
    }
}

impl Drop for SharedSteps {
    fn drop(&mut self) {
        if self.entered {
            CALL_STEPS.with(|left| left.set(None));
        }
    }
}

/// The index of the session that is editing on this thread, if one is.
fn current() -> Option<Arc<Mutex<ReaderIndex>>> {
    CURRENT.with(|current| current.borrow().clone())
}

/// The steps of the evaluator that the call that is making the commits on this thread has left, while a call shares one budget ([`SharedSteps`]); `None` while none does.
pub(crate) fn shared_steps_left() -> Option<u64> {
    CALL_STEPS.with(Cell::get)
}

/// `diacraft_calc::commit_changed` for what an editing command changed: with the index of the session that is editing, if one is, and within the steps the call has left, if it shares a
/// budget ([`SharedSteps`]).
pub(crate) fn commit_changed(doc: &mut Document, budget: &Budget, options: EvalOptions, page: u32, changes: &Changes) -> CommitReport {
    let every = EVERY_PAGE.get() && changes.whole_page && !changes.other_pages_worked;
    let said = every.then(|| Changes { other_pages_worked: true, ..changes.clone() });
    let changes = said.as_ref().unwrap_or(changes);
    let left = CALL_STEPS.with(Cell::get);
    let budget = left.map_or(*budget, |left| Budget { steps: budget.steps.min(left), ..*budget });
    let report = commit_with_index(doc, &budget, options, page, changes);
    if let Some(left) = left {
        CALL_STEPS.with(|cell| cell.set(Some(left.saturating_sub(report.stats.steps))));
    }
    report
}

fn commit_with_index(doc: &mut Document, budget: &Budget, options: EvalOptions, page: u32, changes: &Changes) -> CommitReport {
    let Some(kept) = current() else { return commit_changed_across(&mut ReaderIndex::new(), doc, budget, options, page, changes) };
    // A panic in a commit leaves a lock poisoned and the index with nothing in it (`ReaderIndex::sync` takes the graph out before it works on it), which the next
    // commit makes again: the poison says nothing that is not already true.
    let mut index = kept.lock().unwrap_or_else(PoisonError::into_inner);
    let report = commit_changed_across(&mut index, doc, budget, options, page, changes);
    // The `SETF` calls the commit dropped past its caps are added to the edit's count, which the command's answer and the window's status bar say (`setf_note.rs`). A commit
    // with no index is no edit's (the edit that makes commits has both), so the early return above has nothing to add.
    crate::setf_note::note(&report);
    report
}

/// Asks `calc` a question of the listing of the sheets that read other sheets, with the index of the session that is editing, if one is, and within the steps the call has left, if it shares a
/// budget ([`SharedSteps`]), which it takes what the question took off.
pub(crate) fn ask<T>(question: impl FnOnce(&mut ReaderIndex, &Budget, EvalOptions) -> (T, u64)) -> T {
    let options = crate::measure::eval_options();
    let left = CALL_STEPS.with(Cell::get);
    let default = Budget::default();
    let budget = left.map_or(default, |left| Budget { steps: default.steps.min(left), ..default });
    let (answer, used) = match current() {
        Some(kept) => {
            let mut index = kept.lock().unwrap_or_else(PoisonError::into_inner);
            question(&mut index, &budget, options)
        }
        None => question(&mut ReaderIndex::new(), &budget, options),
    };
    if let Some(left) = left {
        CALL_STEPS.with(|cell| cell.set(Some(left.saturating_sub(used))));
    }
    answer
}

/// Whether any sheet of `doc` names a master (`diacraft_calc::masters_are_named`), asked as [`ask`] asks.
pub(crate) fn masters_are_named(doc: &Document) -> bool {
    ask(|index, budget, options| diacraft_calc::masters_are_named(index, doc, budget, options))
}

/// Whether a sheet no page holds can read one of `cells`, written on such sheets (`diacraft_calc::read_off_the_pages`), asked as [`ask`] asks.
pub(crate) fn read_off_the_pages(doc: &Document, changed: &[(SheetRef, CellAddr)]) -> bool {
    ask(|index, budget, options| diacraft_calc::read_off_the_pages(index, doc, changed, budget, options))
}

/// `diacraft_calc::changes_between` for what an editing command changed: with the index of the session that is editing, if one is, which remembers the page it compared last.
pub(crate) fn changes_between(before: &Document, after: &Document, page: u32) -> Changes {
    let Some(kept) = current() else { return diacraft_calc::changes_between(before, after, page) };
    let mut index = kept.lock().unwrap_or_else(PoisonError::into_inner);
    changes_between_with(&mut index, before, after, page)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/calc_index/tests.rs"]
mod tests;
