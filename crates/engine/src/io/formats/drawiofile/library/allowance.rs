//! What the instances of library masters may take of the room of an open: the model they add, and the memory the finish works their values out in.
//!
//! A group master's figures are measured on a drawing of its own, with one instance and then a second: what the second adds is what each after the first adds. The finish works the pages
//! out one after another, so the page that asks the most counts beside the whole model, and past what the finish stops at (the evaluator's steps and its own memory) nothing is charged.

mod instance_cost;

pub(super) use instance_cost::measure;

use instance_cost::InstanceCost;
use std::collections::BTreeMap;

use diacraft_calc::{Budget, Scope, commit_scratch_estimate};
use diacraft_doc::Document;

/// The room the open has for the masters and their instances, and what is taken of it: the model that was added, and the memo of each page.
#[derive(Debug)]
pub(super) struct Allowance {
    limit: u64,
    model: u64,
    memo: Vec<u64>,
}

impl Allowance {
    /// `limit` bytes for what the swap adds, beside the memo the pages of `doc` ask as they are.
    pub(super) fn new(doc: &Document, limit: u64) -> Self {
        let memo = doc.pages.iter().map(|page| commit_scratch_estimate(doc, Scope::Page(page.id))).collect();
        Self { limit, model: 0, memo }
    }

    /// Takes `master` bytes and the instances `on` each page of a master whose instances cost `cost` (`None` for one that is no group). `false`, with nothing taken, when they do
    /// not fit beside what was taken before.
    pub(super) fn take(&mut self, master: u64, cost: Option<&InstanceCost>, on: &BTreeMap<usize, u64>) -> bool {
        let all = on.values().fold(0_u64, |sum, n| sum.saturating_add(*n));
        let added = master.saturating_add(cost.map_or(0, |cost| cost.model_of(all)));
        let model = self.model.saturating_add(added);
        let mut memo = self.memo.clone();
        if let Some(cost) = cost {
            for (page, n) in on {
                if let Some(held) = memo.get_mut(*page) {
                    *held = held.saturating_add(cost.memo_of(*n)).min(Budget::DEFAULT_BYTES);
                }
            }
        }
        let peak = memo.iter().copied().max().unwrap_or(0);
        if model.saturating_add(peak) > self.limit {
            return false;
        }
        (self.model, self.memo) = (model, memo);
        true
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/library/allowance/tests.rs"]
mod tests;
